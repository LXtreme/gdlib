#![doc = include_str!("../README.md")]

pub mod core;
pub mod deserialiser;
pub mod gdlevel;
pub mod gdobj;
pub mod serialiser;

#[cfg(test)]
mod tests {
    use std::time::Instant;

    use crate::{
        deserialiser::decode_levels_to_string,
        gdlevel::{Level, Levels},
        gdobj::{
            Event, GDObject, GDValue, MoveEasing,
            ids::properties::{COLOUR_CHANNEL, DURATION_GROUP_TRIGGER_CHANCE, OPACITY},
            misc::default_block,
            triggers::{self, DefaultMove, advanced_random_trigger, move_trigger},
        },
    };

    fn benchmark<F: Fn() -> R, R>(name: &str, f: F) -> R {
        let start = Instant::now();
        let result = f();
        println!(
            "{name}: {:.3}ms",
            start.elapsed().as_micros() as f64 / 1000.0
        );
        return result;
    }

    // ── defaults correctness tests ────────────────────────────────────────────

    /// from_id(1) should parse the default block string and give id == 1 with x==0, y==0.
    #[test]
    fn from_id_default_block() {
        let obj = GDObject::from_id(1);
        assert_eq!(obj.id, 1, "id should be 1");
        assert_eq!(
            obj.get_property(crate::gdobj::ids::properties::X_POS),
            Some(&GDValue::Float(0.0)),
            "x should be 0"
        );
        assert_eq!(
            obj.get_property(crate::gdobj::ids::properties::Y_POS),
            Some(&GDValue::Float(0.0)),
            "y should be 0"
        );
    }

    /// from_id(29) should give a colour trigger with its default colour-channel property.
    #[test]
    fn from_id_colour_trigger_defaults() {
        use crate::gdobj::ColourChannel;
        let obj = GDObject::from_id(29);
        assert_eq!(obj.id, 29);
        assert_eq!(
            obj.get_property(COLOUR_CHANNEL),
            Some(&GDValue::ColourChannel(ColourChannel::Background)),
            "default colour channel should be Background (1000)"
        );
        assert_eq!(
            obj.get_property(DURATION_GROUP_TRIGGER_CHANCE),
            Some(&GDValue::Float(0.5)),
            "default fade time should be 0.5"
        );
        assert_eq!(
            obj.get_property(OPACITY),
            Some(&GDValue::Float(1.0)),
            "default opacity should be 1.0"
        );
    }

    /// from_id for an unknown id should fall back to a bare object with no properties.
    #[test]
    fn from_id_unknown_falls_back_to_bare() {
        let obj = GDObject::from_id(99999);
        assert_eq!(obj.id, 99999);
        assert!(obj.properties.is_empty(), "unknown id should produce no properties");
    }

    /// Setters applied after from_id should override defaults, not duplicate them.
    #[test]
    fn from_id_setter_overrides_default() {
        let obj = GDObject::from_id(1).pos(100.0, 200.0);
        assert_eq!(
            obj.get_property(crate::gdobj::ids::properties::X_POS),
            Some(&GDValue::Float(100.0))
        );
        assert_eq!(
            obj.get_property(crate::gdobj::ids::properties::Y_POS),
            Some(&GDValue::Float(200.0))
        );
        // properties vec must not contain duplicate keys
        let mut keys: Vec<u16> = obj.properties.iter().map(|(k, _)| *k).collect();
        keys.dedup();
        assert_eq!(keys.len(), obj.properties.len(), "no duplicate property keys");
    }

    /// apply_defaults should fill in missing props without overwriting existing ones.
    #[test]
    fn apply_defaults_does_not_overwrite() {
        let mut obj = GDObject::new(1);
        obj.set_property(crate::gdobj::ids::properties::X_POS, GDValue::Float(42.0));
        obj.apply_defaults();
        assert_eq!(
            obj.get_property(crate::gdobj::ids::properties::X_POS),
            Some(&GDValue::Float(42.0)),
            "apply_defaults must not overwrite already-set properties"
        );
        assert_eq!(
            obj.get_property(crate::gdobj::ids::properties::Y_POS),
            Some(&GDValue::Float(0.0)),
            "apply_defaults should fill in missing y"
        );
    }

    /// parse_str → to_string should be a stable round-trip for the default block string.
    #[test]
    fn parse_to_string_round_trip() {
        let original = "1,1,2,0,3,0;";
        let obj = GDObject::parse_str(original);
        let serialised = obj.to_string();
        let obj2 = GDObject::parse_str(&serialised);
        assert_eq!(obj.id, obj2.id);
        assert_eq!(obj.properties, obj2.properties, "round-trip should be stable");
    }

    /// properties vec must always be sorted by key (invariant relied on by binary_search).
    #[test]
    fn properties_always_sorted() {
        let obj = GDObject::from_id(29)
            .pos(5.0, 10.0)
            .groups([3i16, 1i16, 2i16]);
        let keys: Vec<u16> = obj.properties.iter().map(|(k, _)| *k).collect();
        let mut sorted = keys.clone();
        sorted.sort();
        assert_eq!(keys, sorted, "properties must be kept in sorted key order");
    }

    /// Parent groups parsed from PARENT_GROUPS (274) must survive a round-trip.
    #[test]
    fn parent_groups_round_trip() {
        use crate::gdobj::Group;
        let raw = "1,1,2,0,3,0,57,\"3.5\",274,\"3.7\";";
        let obj = GDObject::parse_str(raw);

        let groups = obj.get_groups();
        assert!(groups.contains(&Group::Regular(3)), "group 3 should be Regular");
        assert!(groups.contains(&Group::Regular(5)), "group 5 should be Regular");
        assert!(groups.contains(&Group::Parent(3)), "group 3 should also appear as Parent");
        assert!(groups.contains(&Group::Parent(7)), "group 7 should be Parent");

        let serialised = obj.to_string();
        let obj2 = GDObject::parse_str(&serialised);
        let mut g1 = obj.get_groups();
        let mut g2 = obj2.get_groups();
        g1.sort();
        g2.sort();
        assert_eq!(g1, g2, "parent/regular groups must survive a round-trip");
    }

    /// Setting a bool property to false must NOT emit it in to_string output.
    #[test]
    fn false_bool_not_emitted() {
        let obj = GDObject::from_id(1)
            .pos(0.0, 0.0)
            .dont_fade(false)
            .no_glow(false);
        let s = obj.to_string();
        assert!(
            !s.contains(",64,"),
            "false DONT_FADE (64) must not appear in output: {s}"
        );
        assert!(
            !s.contains(",96,"),
            "false NO_GLOW (96) must not appear in output: {s}"
        );
    }

    /// Setting a bool property to true must still be emitted.
    #[test]
    fn true_bool_is_emitted() {
        let obj = GDObject::from_id(1).pos(0.0, 0.0).dont_fade(true);
        let s = obj.to_string();
        assert!(
            s.contains(",64,1"),
            "true DONT_FADE (64) must appear in output: {s}"
        );
    }

    /// groups() must preserve any existing parent groups on the object.
    #[test]
    fn groups_setter_preserves_parent_groups() {
        use crate::gdobj::Group;
        let raw = "1,1,2,0,3,0,57,\"1.2\",274,\"3\";";
        let obj = GDObject::parse_str(raw).groups([10i16, 20i16]);

        let groups = obj.get_groups();
        assert!(groups.contains(&Group::Regular(10)), "regular 10 should be present");
        assert!(groups.contains(&Group::Regular(20)), "regular 20 should be present");
        assert!(!groups.contains(&Group::Regular(1)), "old regular 1 should be gone");
        assert!(!groups.contains(&Group::Regular(2)), "old regular 2 should be gone");
        assert!(groups.contains(&Group::Parent(3)), "parent 3 must be preserved");
    }

    /// parent_groups() must replace existing parent groups but preserve regular groups.
    #[test]
    fn parent_groups_setter_preserves_regular_groups() {
        use crate::gdobj::Group;
        let raw = "1,1,2,0,3,0,57,\"5.6\",274,\"7\";";
        let obj = GDObject::parse_str(raw).parent_groups([99i16]);

        let groups = obj.get_groups();
        assert!(groups.contains(&Group::Regular(5)), "regular 5 must survive");
        assert!(groups.contains(&Group::Regular(6)), "regular 6 must survive");
        assert!(!groups.contains(&Group::Parent(7)), "old parent 7 should be replaced");
        assert!(groups.contains(&Group::Parent(99)), "new parent 99 should be present");
    }

    /// add_parent_group() must append a parent group without touching regular groups.
    #[test]
    fn add_parent_group_appends() {
        use crate::gdobj::Group;
        let mut obj = GDObject::from_id(1).groups([1i16, 2i16]);
        obj.add_parent_group(42);

        let groups = obj.get_groups();
        assert!(groups.contains(&Group::Regular(1)), "regular 1 must remain");
        assert!(groups.contains(&Group::Regular(2)), "regular 2 must remain");
        assert!(groups.contains(&Group::Parent(42)), "parent 42 must be added");
        let mut keys: Vec<_> = groups.iter().map(|g| (g.id(), matches!(g, Group::Parent(_)))).collect();
        keys.dedup();
        assert_eq!(keys.len(), groups.len(), "no duplicate groups");
    }

    #[test]
    fn decode_savefile() {
        benchmark("savefile parse", || {
            assert!(decode_levels_to_string().is_ok())
        })
    }

    #[test]
    fn parse_to_levels_obj() {
        let raw_levels_savefile = decode_levels_to_string().unwrap();
        Levels::from_decrypted(raw_levels_savefile).unwrap();
    }

    #[test]
    fn read_objs() {
        let mut levels = Levels::from_local().unwrap();
        let first_level = levels.levels.first_mut().unwrap();
        let data = first_level.get_decrypted_data().unwrap();

        for (idx, obj) in data.objects.iter().enumerate() {
            println!("{idx}: {obj:?}");
        }
    }

    #[test]
    fn move_constructor() {
        let mut level = Level::new("move trigger t3st", "gdlib", None, None);
        level.add_object(
            move_trigger(
                triggers::MoveMode::Default(DefaultMove {
                    dx: 45.0,
                    dy: 54.0,
                    x_lock: None,
                    y_lock: None,
                }),
                17.38,
                679,
                false,
                true,
                Some((MoveEasing::ElasticInOut, 1.50)),
            )
            .pos(45.0, 45.0)
            .dont_fade(true),
        );

        let mut levels = Levels::from_local().unwrap();
        levels.add_level(level);
        levels.export_to_savefile_with_backup().unwrap();
    }

    #[test]
    fn level_display_test() {
        let mut levels = Levels::from_local().unwrap();
        let level = levels.levels.get_mut(0).unwrap();
        println!("Level info: {level}");
        println!(
            "Unused groups: {:?}",
            level.get_decrypted_data().unwrap().get_unused_groups()
        );
        println!(
            "Used groups: {:?}",
            level.get_decrypted_data().unwrap().get_used_groups()
        );
    }

    #[test]
    fn obj_properties() {
        let block = default_block()
            .center_effect(true)
            .editor_layer_1(4)
            .dont_fade(true)
            .groups([2i16, 3i16, 1738i16])
            .extra_sticky(true)
            .no_glow(true)
            .set_z_layer(crate::gdobj::ZLayer::B3)
            .set_base_colour(crate::gdobj::ColourChannel::Background);

        let mut level = Level::new("porpeties", "gdlib", None, None);
        level.add_object(block);

        level.export_to_gmd("GMDS/properties.gmd").unwrap();
    }

    #[test]
    fn adv_random() {
        let mut level = Level::new("adv random", "gdlib", None, None);
        level.add_object(
            advanced_random_trigger(vec![(50, 10), (60, 20), (70, 5), (80, 25), (90, 2)])
                .pos(45.0, 45.0),
        );
        let _ = level.export_to_gmd("GMDS/adv_random.gmd");
    }

    #[test]
    fn big_level_parse() {
        let level = Level::from_gmd("GMD_tests/big.gmd").unwrap();
        benchmark("Big level parse", || level.get_decrypted_data());
    }

    #[test]
    fn ref_vs_copy_benchmark() {
        let count = 50;
        let mut ref_time: u128 = 0;
        let mut copy_time: u128 = 0;

        let level = Level::from_gmd("GMD_tests/All Object IDs.gmd").unwrap();
        for _ in 0..count {
            {
                let start = Instant::now();
                let _ = level.get_decrypted_data();
                copy_time += start.elapsed().as_nanos();
            }
            {
                let mut level = Level::from_gmd("GMD_tests/All Object IDs.gmd").unwrap();
                let start = Instant::now();
                let _ = level.get_decrypted_data_ref();
                ref_time += start.elapsed().as_nanos();
            }
        }
        let objs = level.get_decrypted_data().unwrap().objects.len();
        let avg_copy_time = copy_time as f64 / (1_000 * count) as f64;
        let avg_ref_time = ref_time as f64 / (1_000 * count) as f64;

        println!(
            "Objects: {objs}; {count} tests\nAverage copy time: {:.3}us\nAverage ref time: {:.3}us\nAverage copy time per object: {:.3}us\nAverage ref time per object: {:.3}us",
            avg_copy_time,
            avg_ref_time,
            avg_copy_time / objs as f64,
            avg_ref_time / objs as f64,
        );
    }

    #[test]
    fn level_info() {
        let levels = Levels::from_local().unwrap();
        let level = &levels.levels[0];
        println!("{level:#?}")
    }

    #[test]
    fn trigger() {
        let level = match Level::from_gmd("GMDS/Unnamed 25.gmd") {
            Ok(l) => l,
            Err(_) => { println!("GMDS/Unnamed 25.gmd not found, skipping"); return; }
        };
        let data = level.get_decrypted_data().unwrap();
        for obj in data.objects {
            println!("{obj:?}");
            println!("{}", obj.to_string())
        }
    }

    #[test]
    fn serialise_level_benchmark() {
        let mut level = Level::from_gmd("GMD_tests/big.gmd").unwrap();
        level.decrypt_level_data();
        let _ = benchmark("big.gmd serialise", || {
            level.export_to_gmd("GMD_tests/big2.gmd")
        });
    }

    #[test]
    fn local_levels_parse_benchmark() {
        benchmark("local levels parse", || Levels::from_local().unwrap());
    }

    #[test]
    fn _temp_trigger_from_savefile() {
        let levels = Levels::from_local().unwrap();
        let level = &levels.levels[0];
        let data = level.get_decrypted_data().unwrap();
        for obj in data.objects {
            println!("{obj:?}");
            println!("{}", obj.to_string())
        }
    }

    #[test]
    fn event_trigger_test() {
        let mut level = Level::new("event trigger test", "gdlib", None, None);
        level.add_object(
            crate::gdobj::triggers::event_trigger(
                123,
                vec![Event::BallSwitch, Event::FallSpeedLow],
                0,
                crate::gdobj::ExtraID2::All,
            )
            .pos(45.0, 45.0),
        );
    }
}