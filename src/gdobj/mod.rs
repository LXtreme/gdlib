//! This module contains the GDObject struct, used for parsing to/from raw object strings
use std::fmt::{Debug, Display, Write};

use crate::gdobj::{
    ids::properties::{
        CENTER_EFFECT, DONT_BOOST_X, DONT_BOOST_Y, DONT_ENTER, DONT_FADE, EDITOR_LAYER_1,
        EDITOR_LAYER_2, ENTER_EFFECT_CHANNEL, EXTRA_STICKY, GRIP_SLOPE, GROUPS,
        HAS_EXTENDED_COLLISION, HIDDEN, IS_AREA_PARENT, IS_GROUP_PARENT, IS_HIGH_DETAIL,
        IS_ICE_BLOCK, MATERIAL_CONTROL_ID, MULTITRIGGERABLE, NO_AUDIO_SCALE, NO_GLOW,
        NO_OBJECT_EFFECTS, NO_PARTICLES, NO_TOUCH, NONSTICK_X, NONSTICK_Y, OBJECT_COLOUR,
        OBJECT_ID, OBJECT_MATERIAL, PARENT_GROUPS, PASSABLE, REVERSES_GAMEPLAY, ROTATION,
        SCALE_STICK, SECONDARY_COLOUR, SINGLE_PLAYER_TOUCH, SPAWN_TRIGGERABLE, TOUCH_TRIGGERABLE,
        X_POS, X_SCALE, Y_POS, Y_SCALE, Z_LAYER, Z_ORDER,
    },
    lookup::get_property_type,
};
use itoa;
use smallvec::SmallVec;

pub mod ids;
pub mod lookup;
pub mod misc;
pub mod triggers;

pub mod animation_ids {
    #[repr(i32)]
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub enum BigBeast {
        Bite = 0,
        Attack01 = 1,
        Attack01End = 2,
        Idle01 = 3,
    }
    #[repr(i32)]
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub enum Bat {
        Idle01 = 0,
        Idle02 = 1,
        Idle03 = 2,
        Attack01 = 3,
        Attack02 = 4,
        Attack02End = 5,
        Sleep = 6,
        SleepLoop = 7,
        SleepEnd = 8,
        Attack02Loop = 9,
    }
    #[repr(i32)]
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub enum Spikeball {
        Idle01 = 0,
        Idle02 = 1,
        ToAttack01 = 2,
        Attack01 = 3,
        Attack02 = 4,
        ToAttack03 = 5,
        Attack03 = 6,
        Idle03 = 7,
        FromAttack03 = 8,
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Anim {
    Other(i32),
    BigBeast(animation_ids::BigBeast),
    Bat(animation_ids::Bat),
    Spikeball(animation_ids::Spikeball),
}

impl Anim {
    pub fn as_i32(&self) -> i32 {
        match self {
            Self::Bat(b) => *b as i32,
            Self::BigBeast(b) => *b as i32,
            Self::Spikeball(s) => *s as i32,
            Self::Other(i) => *i,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Item {
    Counter(i16),
    Timer(i16),
    Points,
    Attempts,
    MainTime,
}

impl Item {
    pub fn get_type(&self) -> ItemType {
        match self {
            Self::Attempts => ItemType::Attempts,
            Self::Counter(_) => ItemType::Counter,
            Self::MainTime => ItemType::MainTime,
            Self::Points => ItemType::Points,
            Self::Timer(_) => ItemType::Timer,
        }
    }
    pub fn get_type_as_i32(&self) -> i32 {
        self.get_type() as i32
    }
    pub fn as_special_mode(&self) -> Option<CounterMode> {
        match self {
            Self::Attempts => Some(CounterMode::Attempts),
            Self::MainTime => Some(CounterMode::MainTime),
            Self::Points => Some(CounterMode::Points),
            _ => None,
        }
    }
    pub fn as_special_mode_i32(&self) -> i32 {
        self.as_special_mode().unwrap() as i32
    }

    pub fn id(&self) -> i16 {
        match self {
            Self::Counter(c) => *c,
            Self::Timer(t) => *t,
            _ => 0,
        }
    }
}

/// Enum for counter types
#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ItemType {
    Counter = 1,
    Timer = 2,
    Points = 3,
    MainTime = 4,
    Attempts = 5,
}

/// Enum for counter modes
#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CounterMode {
    Attempts = -3,
    Points = -2,
    MainTime = -1,
}

#[repr(u8)]
#[derive(Debug, Clone, Eq, PartialEq, Hash, Copy)]
pub enum GDObjPropType {
    Int,
    Float,
    Text,
    Bool,
    Group,
    Item,
    Easing,
    EventsList,
    ColourChannel,
    Toggle,
    Unknown,
}

#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ZLayer {
    B5 = -5,
    B4 = -3,
    B3 = -1,
    B2 = 1,
    B1 = 3,
    #[default]
    Default = 0,
    T1 = 5,
    T2 = 7,
    T3 = 9,
    T4 = 11,
}

impl ZLayer {
    pub fn from_i32(int: i32) -> Self {
        match int {
            -5 => Self::B5,
            -3 => Self::B4,
            -1 => Self::B3,
            1 => Self::B2,
            3 => Self::B1,
            5 => Self::T1,
            7 => Self::T2,
            9 => Self::T3,
            11 => Self::T4,
            _ => Self::Default,
        }
    }
}

/// Enum for colour channels and their IDs
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ColourChannel {
    Channel(i32),
    Background,
    Ground1,
    Ground2,
    Line,
    #[default]
    Object,
    ThreeDLine,
    MiddleGround,
    MiddleGround2,
    P1,
    P2,
}

impl ColourChannel {
    pub fn as_i32(&self) -> i32 {
        match self {
            Self::Background => 1000,
            Self::Channel(n) => *n,
            Self::Ground1 => 1001,
            Self::Ground2 => 1009,
            Self::Line => 1002,
            Self::Object => 1004,
            Self::ThreeDLine => 1003,
            Self::MiddleGround => 1013,
            Self::MiddleGround2 => 1014,
            Self::P1 => 1005,
            Self::P2 => 1006,
        }
    }

    pub fn from_i32(c: i32) -> Self {
        match c {
            1000 => Self::Background,
            1001 => Self::Ground1,
            1009 => Self::Ground2,
            1002 => Self::Line,
            1004 => Self::Object,
            1003 => Self::ThreeDLine,
            1013 => Self::MiddleGround,
            1014 => Self::MiddleGround2,
            1005 => Self::P1,
            1006 => Self::P2,
            n => Self::Channel(n),
        }
    }
}

/// Enum for all the move easings
#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum MoveEasing {
    #[default]
    None = 0,
    EaseInOut = 1,
    EaseIn = 2,
    EaseOut = 3,
    ElasticInOut = 4,
    ElasticIn = 5,
    ElasticOut = 6,
    BounceInOut = 7,
    BounceIn = 8,
    BounceOut = 9,
    ExponentialInOut = 10,
    ExponentialIn = 11,
    ExponentialOut = 12,
    SineInOut = 13,
    SineIn = 14,
    SineOut = 15,
    BackInOut = 16,
    BackIn = 17,
    BackOut = 18,
}

impl MoveEasing {
    pub fn from_i32(i: i32) -> Self {
        match i {
            1 => Self::EaseInOut,
            2 => Self::EaseIn,
            3 => Self::EaseOut,
            4 => Self::ElasticInOut,
            5 => Self::ElasticIn,
            6 => Self::ElasticOut,
            7 => Self::BounceInOut,
            8 => Self::BounceIn,
            9 => Self::BounceOut,
            10 => Self::ExponentialInOut,
            11 => Self::ExponentialIn,
            12 => Self::ExponentialOut,
            13 => Self::SineInOut,
            14 => Self::SineIn,
            15 => Self::SineOut,
            16 => Self::BackInOut,
            17 => Self::BackIn,
            18 => Self::BackOut,
            _ => Self::None,
        }
    }
}

const LIST_ALLOCSIZE: usize = 5;

#[derive(Debug, Clone, PartialEq)]
pub enum GDValue {
    Int(i32),
    Float(f64),
    Bool(bool),
    Toggle(bool),
    Group(i16),
    Item(i16),
    GroupList(smallvec::SmallVec<[Group; LIST_ALLOCSIZE]>),
    ProbabilitiesList(smallvec::SmallVec<[(i16, i32); LIST_ALLOCSIZE]>),
    Easing(MoveEasing),
    ColourChannel(ColourChannel),
    ZLayer(ZLayer),
    Events(Vec<Event>),
    String(String), // fallback
}

#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Event {
    // zamn!! that's a lot of events
    TinyLanding = 1,
    FeatherLanding = 2,
    SoftLanding = 3,
    NormalLanding = 4,
    HardLanding = 5,
    HitHead = 6,
    OrbTouched = 7,
    OrbActivated = 8,
    PadActivated = 9,
    GravityInverted = 10,
    GravityRestored = 11,
    NormalJump = 12,
    RobotBoostStart = 13,
    RobotBoostStop = 14,
    UFOJump = 15,
    ShipBoostStart = 16,
    ShipBoostEnd = 17,
    SpiderTeleport = 18,
    BallSwitch = 19,
    SwingSwitch = 20,
    WavePush = 21,
    WaveRelease = 22,
    DashStart = 23,
    DashStop = 24,
    Teleported = 25,
    PortalNormal = 26,
    PortalShip = 27,
    PortalBall = 28,
    PortalUFO = 29,
    PortalWave = 30,
    PortalRobot = 31,
    PortalSpider = 32,
    PortalSwing = 33,
    YellowOrb = 34,
    PinkOrb = 35,
    RedOrb = 36,
    GravityOrb = 37,
    GreenOrb = 38,
    DropOrb = 39,
    CustomOrb = 40,
    DashOrb = 41,
    GravityDashOrb = 42,
    SpiderOrb = 43,
    TeleportOrb = 44,
    YellowPad = 45,
    PinkPad = 46,
    RedPad = 47,
    GravityPad = 48,
    SpiderPad = 49,
    PortalGravityFlip = 50,
    PortalGravityNormal = 51,
    PortalGravityInvert = 52,
    PoratlFlip = 53,
    PortalUnflip = 54,
    PortalNormalScale = 55,
    PortalMiniScale = 56,
    PortalDualOn = 57,
    PortalDualOff = 58,
    PortalTeleport = 59,
    Checkpoint = 60,
    DestroyBlock = 61,
    UserCoin = 62,
    PickupItem = 63,
    FallLow = 65,
    FallMed = 66,
    FallHigh = 67,
    FallVHigh = 68,
    JumpPush = 69,
    JumpRelease = 70,
    LeftPush = 71,
    LeftRelease = 72,
    RightPush = 73,
    RightRelease = 74,
    PlayerReversed = 75,
    CheckpointRespawn = 64, // <- intentionally placed here, the ordering follows that in gd.
    FallSpeedLow = 76,
    FallSpeedMed = 77,
    FallSpeedHigh = 78,
}

impl Event {
    /// Converts the event ID to the variant of the [`Event`] enum. Default to TinyLanding.
    pub fn from_i32(i: i32) -> Self {
        match i {
            1 => Self::TinyLanding,
            2 => Self::FeatherLanding,
            3 => Self::SoftLanding,
            4 => Self::NormalLanding,
            5 => Self::HardLanding,
            6 => Self::HitHead,
            7 => Self::OrbTouched,
            8 => Self::OrbActivated,
            9 => Self::PadActivated,
            10 => Self::GravityInverted,
            11 => Self::GravityRestored,
            12 => Self::NormalJump,
            13 => Self::RobotBoostStart,
            14 => Self::RobotBoostStop,
            15 => Self::UFOJump,
            16 => Self::ShipBoostStart,
            17 => Self::ShipBoostEnd,
            18 => Self::SpiderTeleport,
            19 => Self::BallSwitch,
            20 => Self::SwingSwitch,
            21 => Self::WavePush,
            22 => Self::WaveRelease,
            23 => Self::DashStart,
            24 => Self::DashStop,
            25 => Self::Teleported,
            26 => Self::PortalNormal,
            27 => Self::PortalShip,
            28 => Self::PortalBall,
            29 => Self::PortalUFO,
            30 => Self::PortalWave,
            31 => Self::PortalRobot,
            32 => Self::PortalSpider,
            33 => Self::PortalSwing,
            34 => Self::YellowOrb,
            35 => Self::PinkOrb,
            36 => Self::RedOrb,
            37 => Self::GravityOrb,
            38 => Self::GreenOrb,
            39 => Self::DropOrb,
            40 => Self::CustomOrb,
            41 => Self::DashOrb,
            42 => Self::GravityDashOrb,
            43 => Self::SpiderOrb,
            44 => Self::TeleportOrb,
            45 => Self::YellowPad,
            46 => Self::PinkPad,
            47 => Self::RedPad,
            48 => Self::GravityPad,
            49 => Self::SpiderPad,
            50 => Self::PortalGravityFlip,
            51 => Self::PortalGravityNormal,
            52 => Self::PortalGravityInvert,
            53 => Self::PoratlFlip,
            54 => Self::PortalUnflip,
            55 => Self::PortalNormalScale,
            56 => Self::PortalMiniScale,
            57 => Self::PortalDualOn,
            58 => Self::PortalDualOff,
            59 => Self::PortalTeleport,
            60 => Self::Checkpoint,
            61 => Self::DestroyBlock,
            62 => Self::UserCoin,
            63 => Self::PickupItem,
            65 => Self::FallLow,
            66 => Self::FallMed,
            67 => Self::FallHigh,
            68 => Self::FallVHigh,
            69 => Self::JumpPush,
            70 => Self::JumpRelease,
            71 => Self::LeftPush,
            72 => Self::LeftRelease,
            73 => Self::RightPush,
            74 => Self::RightRelease,
            75 => Self::PlayerReversed,
            64 => Self::CheckpointRespawn,
            76 => Self::FallSpeedLow,
            77 => Self::FallSpeedMed,
            // this will be the default because i said so
            // it has event id 78
            _ => Self::FallSpeedHigh,
        }
    }
}

#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ExtraID2 {
    #[default]
    All = 0,
    P1 = 1,
    P2 = 2,
}

// for debug purposes

// fn parse_with_err_handle<T>(s: &str, p: u16) -> T
// where
//     T: FromStr + Default + Display,
//     <T as FromStr>::Err: Debug,
// {
//     match s.parse::<T>() {
//         Ok(n) => n,
//         Err(e) => {
//             println!(
//                 "Error with parsing property {p} with value {s}, type {} ({e:?})",
//                 type_name::<T>()
//             );
//             T::default()
//         }
//     }
// }

macro_rules! parse {
    ($v:expr => $t:ty) => {
        $v.parse::<$t>().unwrap_or_default()
    };
}

impl GDValue {
    pub fn from(t: GDObjPropType, s: &str) -> Self {
        match t {
            GDObjPropType::Bool => Self::Bool(s == "1"),
            GDObjPropType::Toggle => Self::Toggle(s == "1"),
            GDObjPropType::ColourChannel => Self::ColourChannel(ColourChannel::from_i32(
                s.parse::<i32>().unwrap_or_default(),
            )),
            GDObjPropType::Easing => {
                Self::Easing(MoveEasing::from_i32(s.parse::<i32>().unwrap_or_default()))
            }
            GDObjPropType::Float => Self::Float(s.parse::<f64>().unwrap_or_default()),
            GDObjPropType::Int => Self::Int(s.parse::<i32>().unwrap_or_default()),
            GDObjPropType::EventsList => Self::Events(
                s.split('.')
                    .map(|i| Event::from_i32(parse!(i => i32)))
                    .collect(),
            ),
            GDObjPropType::Group => Self::Group(s.parse::<i16>().unwrap_or_default()),
            GDObjPropType::Item => Self::Item(s.parse::<i16>().unwrap_or_default()),
            GDObjPropType::Text | GDObjPropType::Unknown => Self::String(s.to_owned()),
        }
    }

    #[inline(always)]
    pub fn from_group_list(g: Vec<Group>) -> Self {
        Self::GroupList(SmallVec::from_vec(g))
    }

    #[inline(always)]
    pub fn parents_group_list(g: Vec<Group>) -> Self {
        Self::GroupList(SmallVec::from_vec(
            g.into_iter().filter(|g| matches!(g, Group::Parent(_))).collect(),
        ))
    }

    #[inline(always)]
    pub fn from_prob_list(g: Vec<(i16, i32)>) -> Self {
        Self::ProbabilitiesList(SmallVec::from_vec(g))
    }

    #[inline(always)]
    pub fn colour_channel(s: &str) -> Self {
        Self::ColourChannel(ColourChannel::from_i32(s.parse().unwrap_or(0)))
    }

    #[inline(always)]
    pub fn zlayer(s: &str) -> Self {
        Self::ZLayer(ZLayer::from_i32(s.parse().unwrap_or(0)))
    }
}

macro_rules! fmt_inttuples {
    // Vec<(int, int)>
    ($vals:expr, $i_buf:expr) => {{
        let mut items_str = String::with_capacity($vals.len() * 8);
        for (idx, item) in $vals.iter().enumerate() {
            if idx != 0 {
                items_str.push('.');
            }
            items_str.push_str($i_buf.format(item.0));
            items_str.push('.');
            items_str.push_str($i_buf.format(item.1));
        }
        items_str
    }};
}

impl Display for GDValue {
    // also the serialisation
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut i_buf = itoa::Buffer::new();
        let mut d_buf = dtoa::Buffer::new();

        match self {
            GDValue::Bool(b) => write!(f, "{}", if *b { '1' } else { '0' }),
            GDValue::Toggle(b) => write!(
                f,
                "{}",
                match b {
                    true => "1",
                    false => "-1",
                }
            ),
            GDValue::ColourChannel(v) => write!(f, "{}", i_buf.format(v.as_i32())),
            GDValue::Easing(v) => write!(f, "{}", i_buf.format(*v as i32)),
            GDValue::Float(v) => write!(f, "{}", d_buf.format(*v)),
            GDValue::Group(v) | GDValue::Item(v) => write!(f, "{}", i_buf.format(*v)),
            GDValue::GroupList(v) => {
                // Only emit the regular-group IDs here; parent groups are
                // emitted separately via the PARENT_GROUPS key in to_string().
                let mut first = true;
                for g in v.iter().filter(|g| matches!(g, Group::Regular(_))) {
                    if !first { write!(f, ".")?; }
                    write!(f, "{}", i_buf.format(g.id()))?;
                    first = false;
                }
                Ok(())
            }
            GDValue::ProbabilitiesList(v) => write!(f, "{}", fmt_inttuples!(v, i_buf)),
            GDValue::Int(v) => write!(f, "{}", i_buf.format(*v)),
            GDValue::String(v) => write!(f, "{v}"),
            GDValue::ZLayer(v) => write!(f, "{}", i_buf.format(*v as i32)),
            GDValue::Events(evts) => {
                let mut first = true;
                for e in evts.iter() {
                    if !first { write!(f, ".")?; }
                    write!(f, "{}", i_buf.format(*e as i32))?;
                    first = false;
                }
                Ok(())
            }
        }
    }
}

#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub struct GDObjProperty {
    pub name: u16,
    pub desc: &'static str,
    pub arg_type: GDObjPropType,
}

// Map of all object ids to names: (id, name)
const OBJECT_NAMES: &[(i32, &str)] = &[
    (1, "Default block"),
    (2, "Waffle block floor"),
    (3, "Waffle block corner"),
    (4, "Waffle block inner corner"),
    (5, "Waffle block filler"),
    (6, "Waffle block no bottom"),
    (7, "Waffle block straight"),
    (8, "Spike"),
    (9, "Ground spikes"),
    (10, "Normal gravity portal"),
    (11, "Flipped gravity portal"),
    (12, "Cube portal"),
    (13, "Ship portal"),
    (15, "Pulse pole tall"),
    (16, "Pulse pole medium"),
    (17, "Pulse pole short"),
    (18, "Transparent spikes huge"),
    (19, "Transparent spikes big"),
    (20, "Transparent spikes medium"),
    (21, "Transparent spikes small"),
    (22, "No block transition object"),
    (23, "Blocks from top transition object"),
    (24, "Blocks from bottom transition object"),
    (25, "Blocks from left transition object"),
    (26, "Blocks from right transition object"),
    (27, "Scale in transition object"),
    (28, "Scale out transition object"),
    // 29 + 30: mystery colour triggers
    (31, "Start pos"),
    (32, "Enable player trail"),
    (33, "Disable player trail"),
    (34, "Solid startpos"),
    (35, "Yellow pad"),
    (36, "Yellow orb"),
    (39, "Small spike"),
    (40, "Half block default"),
    (41, "Chain tall"),
    (45, "Mirror portal reverse"),
    (46, "Mirror portal normal"),
    (47, "Ball portal"),
    (48, "Transparent clouds big"),
    (49, "Transparent clouds small"),
    (50, "Pulse circle"),
    (51, "Pulse ring"),
    (52, "Pulse heart"),
    (53, "Pulse diamond"),
    (54, "Pulse star"),
    (55, "Random direction transition object"),
    (56, "Away to left transition object"),
    (57, "Away to right transition object"),
    (58, "Away from middle transition object"),
    (59, "Away to middle transition object"),
    (60, "Pulse music note"),
    (61, "Ground spikes wavy"),
    (62, "Wavy block floor"),
    (67, "Blue pad"),
    (83, "Waffle block"),
    (84, "Blue orb"),
    (88, "Buzzsaw big"),
    (89, "Buzzsaw medium"),
    (98, "Buzzsaw small"),
    (99, "Size portal normal"),
    (101, "Size portal small"),
    (111, "UFO portal"),
    (140, "Pink pad"),
    (141, "Pink orb"),
    (200, "Speed portal 0.5x"),
    (201, "Speed portal 1x"),
    (202, "Speed portal 2x"),
    (203, "Speed portal 3x"),
    (286, "Dual portal double"),
    (287, "Dual portal single"),
    (899, "Trigger Colour"),
    (901, "Trigger Move"),
    (914, "Text object"),
    (1006, "Trigger Pulse"),
    (1007, "Trigger Alpha"),
    (1049, "Trigger Toggle"),
    (1268, "Trigger Spawn"),
    (1346, "Trigger Rotation"),
    (1347, "Trigger Follow"),
    (1520, "Trigger Shake"),
    (1585, "Trigger Animate"),
    (1611, "Trigger Count"),
    (1615, "Counter"),
    (1616, "Trigger Stop"),
    (1812, "Trigger On death"),
    (1812, "Trigger follow player y"),
    (1815, "Trigger Collision"),
    (1816, "Collision block"),
    (1818, "BG effect on"),
    (1819, "BG effect off"),
    (1912, "Trigger Random"),
    (1913, "Trigger Camera zoom"),
    (1915, "Don't fade + don't enter transition object"),
    (1917, "Trigger Reverse gameplay"),
    (1932, "Trigger Player control"),
    (1934, "Trigger Song"),
    (1935, "Trigger Time warp"),
    (2016, "Camera guide"),
    (2066, "Trigger Gravity"),
    (2067, "Trigger Scale"),
    (2068, "Trigger Advanced random"),
    (2900, "Trigger rotate gameplay"),
    (2900, "Trigger Middleground config"),
    (3600, "Trigger End"),
    (3604, "Trigger Event"),
    (3606, "BG speed config"),
    (3608, "Trigger Spawn particle"),
    (3609, "Trigger Instant collision"),
    (3612, "MG speed config"),
    (3613, "UI config"),
    (3614, "Trigger Time"),
    (3615, "Trigger Time event"),
    (3617, "Trigger Time control"),
    (3618, "Trigger Reset group"),
    (3619, "Trigger Item edit"),
    (3620, "Trigger Item compare"),
    (3640, "Collision state block"),
    (3641, "Trigger Persistent item"),
    (3643, "Toggle block"),
    (3662, "Trigger Link visible"),
];

/// A Geometry Dash object.
///
/// All properties — position, scale, groups, colour channels, trigger-specific
/// values, etc. — are stored in a single flat `properties` vec keyed by their
/// GD property ID.  Use [`GDObject::from_id`] to create an object pre-seeded
/// with the correct per-ID editor defaults, then call the setter methods to
/// override only what you need.
#[derive(Clone, PartialEq)]
pub struct GDObject {
    pub id: i32,
    pub properties: Vec<(u16, GDValue)>,
}

impl Display for GDObject {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let x     = self.get_f64(X_POS).unwrap_or(0.0);
        let y     = self.get_f64(Y_POS).unwrap_or(0.0);
        let sx    = self.get_f64(X_SCALE).unwrap_or(1.0);
        let sy    = self.get_f64(Y_SCALE).unwrap_or(1.0);
        let angle = self.get_f64(ROTATION).unwrap_or(0.0);

        let groups = self.get_groups();
        let group_str = if groups.is_empty() {
            String::new()
        } else {
            format!(
                " with groups: {}",
                groups.iter().map(|g| g.id().to_string()).collect::<Vec<_>>().join(", ")
            )
        };

        let touchable = self.get_bool(TOUCH_TRIGGERABLE);
        let spawnable = self.get_bool(SPAWN_TRIGGERABLE);
        let multi     = self.get_bool(MULTITRIGGERABLE);

        let mut trigger_conf_str = String::new();
        if spawnable || touchable {
            if multi          { trigger_conf_str += "Multi"; }
            if touchable      { trigger_conf_str += "touchable "; }
            else if spawnable { trigger_conf_str += "spawnable "; }
        }

        write!(
            f,
            "{trigger_conf_str}{} @ ({x}, {y}) scaled to ({sx}, {sy}){group_str} angled to {angle}°",
            self.name(),
        )
    }
}

impl Debug for GDObject {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut property_str = String::with_capacity(self.properties.len() * 32);
        for (property, value) in self.properties.iter() {
            match lookup::PROPERTY_TABLE.get(property).map(|p| p.0) {
                Some(d) => write!(property_str, "\n    - {d}: {value:?}"),
                None    => write!(property_str, "\n    - {property}: {value:?}"),
            }.unwrap();
        }
        write!(f, "{} with properties:{property_str}", <Self as ToString>::to_string(self))
    }
}

impl GDObject {
    /// Parses a raw GD object string into a `GDObject`.
    /// Every property, including position, scale, groups, etc., ends up in `properties`.
    pub fn parse_str(s: &str) -> GDObject {
        let mut obj = GDObject { id: 1, properties: vec![] };

        let mut iter = s.trim_end_matches(';').split(',');
        while let (Some(idx), Some(val)) = (iter.next(), iter.next()) {
            let idx_u16 = match idx.parse::<u16>() {
                Ok(n)  => n,
                Err(_) => match idx.get(2..).and_then(|s| s.parse::<u16>().ok()) {
                    Some(n) => n + 10_000,
                    None    => 65535,
                },
            };

            match idx_u16 {
                OBJECT_ID => obj.id = val.parse().unwrap_or(0),
                // groups need special handling to merge regular + parent groups
                GROUPS => {
                    let existing = obj.get_groups();
                    let mut groups: Vec<Group> = existing;
                    groups.extend(
                        val.trim_matches('"')
                            .split('.')
                            .filter_map(|g| g.parse::<i16>().ok())
                            .map(Group::Regular),
                    );
                    groups.sort();
                    groups.dedup();
                    obj.set_property(GROUPS, GDValue::from_group_list(groups));
                }
                PARENT_GROUPS => {
                    let existing = obj.get_groups();
                    let mut groups: Vec<Group> = existing;
                    groups.extend(
                        val.trim_matches('"')
                            .split('.')
                            .filter_map(|g| g.parse::<i16>().ok())
                            .map(Group::Parent),
                    );
                    groups.sort();
                    groups.dedup();
                    obj.set_property(GROUPS, GDValue::from_group_list(groups));
                }
                n => obj.set_property_raw(n, val),
            }
        }

        obj
    }

    fn set_property_raw(&mut self, p: u16, value: &str) {
        self.set_property(
            p,
            GDValue::from(get_property_type(p).unwrap_or(GDObjPropType::Unknown), value),
        );
    }

    /// Sets the property to `val`, inserting it in sorted order if not already present.
    pub fn set_property(&mut self, p: u16, val: GDValue) {
        match self.properties.binary_search_by_key(&p, |t| t.0) {
            Ok(idx)  => self.properties[idx].1 = val,
            Err(idx) => self.properties.insert(idx, (p, val)),
        }
    }

    /// Removes the property with the given ID.
    pub fn del_property(&mut self, p: u16) {
        if let Ok(idx) = self.properties.binary_search_by_key(&p, |t| t.0) {
            self.properties.remove(idx);
        }
    }

    /// Returns the value of property `p`, or `None` if not present.
    pub fn get_property(&self, p: u16) -> Option<&GDValue> {
        self.properties
            .binary_search_by_key(&p, |t| t.0)
            .ok()
            .map(|i| &self.properties[i].1)
    }

    // ── convenience getters ──────────────────────────────────────────────────

    fn get_f64(&self, p: u16) -> Option<f64> {
        match self.get_property(p) {
            Some(GDValue::Float(v)) => Some(*v),
            Some(GDValue::Int(v))   => Some(*v as f64),
            _ => None,
        }
    }

    fn get_bool(&self, p: u16) -> bool {
        matches!(self.get_property(p), Some(GDValue::Bool(true)))
    }

    /// Returns all groups attached to this object.
    pub fn get_groups(&self) -> Vec<Group> {
        match self.get_property(GROUPS) {
            Some(GDValue::GroupList(v)) => v.to_vec(),
            _ => vec![],
        }
    }

    // ── fluent setters ───────────────────────────────────────────────────────

    /// Sets x position.
    #[inline(always)]
    pub fn x(mut self, x: f64) -> Self {
        self.set_property(X_POS, GDValue::Float(x));
        self
    }

    /// Sets y position.
    #[inline(always)]
    pub fn y(mut self, y: f64) -> Self {
        self.set_property(Y_POS, GDValue::Float(y));
        self
    }

    /// Sets x and y position.
    #[inline(always)]
    pub fn pos(mut self, x: f64, y: f64) -> Self {
        self.set_property(X_POS, GDValue::Float(x));
        self.set_property(Y_POS, GDValue::Float(y));
        self
    }

    /// Translates this object's position by (dx, dy).
    pub fn translate(&mut self, dx: f64, dy: f64) {
        let x = self.get_f64(X_POS).unwrap_or(0.0) + dx;
        let y = self.get_f64(Y_POS).unwrap_or(0.0) + dy;
        self.set_property(X_POS, GDValue::Float(x));
        self.set_property(Y_POS, GDValue::Float(y));
    }

    /// Sets x scale.
    #[inline(always)]
    pub fn xscale(mut self, s: f64) -> Self {
        self.set_property(X_SCALE, GDValue::Float(s));
        self
    }

    /// Sets y scale.
    #[inline(always)]
    pub fn yscale(mut self, s: f64) -> Self {
        self.set_property(Y_SCALE, GDValue::Float(s));
        self
    }

    /// Sets x and y scale.
    #[inline(always)]
    pub fn scale(mut self, x: f64, y: f64) -> Self {
        self.set_property(X_SCALE, GDValue::Float(x));
        self.set_property(Y_SCALE, GDValue::Float(y));
        self
    }

    /// Sets rotation angle.
    #[inline(always)]
    pub fn angle(mut self, a: f64) -> Self {
        self.set_property(ROTATION, GDValue::Float(a));
        self
    }

    /// Sets the regular groups on this object, replacing any existing regular groups.
    /// Parent groups already on the object are preserved.
    pub fn groups<T: IntoIterator<Item = I>, I: Into<Group>>(mut self, groups: T) -> Self {
        // Keep any existing parent groups — callers passing i16s can't express parents,
        // so silently wiping them would be destructive.
        let mut g: Vec<Group> = self.get_groups()
            .into_iter()
            .filter(|g| matches!(g, Group::Parent(_)))
            .collect();
        g.extend(groups.into_iter().map(|v| v.into()));
        g.sort();
        g.dedup();
        self.set_property(GROUPS, GDValue::from_group_list(g));
        self
    }

    /// Sets the parent groups on this object, replacing any existing parent groups.
    /// Regular groups already on the object are preserved.
    pub fn parent_groups<T: IntoIterator<Item = I>, I: Into<i16>>(mut self, groups: T) -> Self {
        let mut g: Vec<Group> = self.get_groups()
            .into_iter()
            .filter(|g| matches!(g, Group::Regular(_)))
            .collect();
        g.extend(groups.into_iter().map(|v| Group::Parent(v.into())));
        g.sort();
        g.dedup();
        self.set_property(GROUPS, GDValue::from_group_list(g));
        self
    }

    /// Adds groups to this object's group list.
    pub fn add_groups<T: IntoIterator<Item = I>, I: Into<Group>>(&mut self, groups: T) {
        let mut existing = self.get_groups();
        existing.extend(groups.into_iter().map(|v| v.into()));
        existing.sort();
        existing.dedup();
        self.set_property(GROUPS, GDValue::from_group_list(existing));
    }

    /// Adds a single group to this object's group list.
    pub fn add_group(&mut self, group: Group) {
        self.add_groups(std::iter::once(group));
    }

    /// Adds a single parent group to this object's group list.
    pub fn add_parent_group(&mut self, id: i16) {
        self.add_groups(std::iter::once(Group::Parent(id)));
    }

    /// Removes a single group (regular or parent) from this object's group list.
    pub fn remove_group(&mut self, group: Group) {
        let mut existing = self.get_groups();
        if let Some(idx) = existing.iter().position(|&g| g == group) {
            existing.swap_remove(idx);
            existing.sort();
            self.set_property(GROUPS, GDValue::from_group_list(existing));
        }
    }

    /// Sets the base colour channel.
    #[inline(always)]
    pub fn set_base_colour(mut self, ch: ColourChannel) -> Self {
        self.set_property(OBJECT_COLOUR, GDValue::ColourChannel(ch));
        self
    }

    /// Sets the detail colour channel.
    #[inline(always)]
    pub fn set_detail_colour(mut self, ch: ColourChannel) -> Self {
        self.set_property(SECONDARY_COLOUR, GDValue::ColourChannel(ch));
        self
    }

    /// Sets the Z-layer.
    #[inline(always)]
    pub fn set_z_layer(mut self, z: ZLayer) -> Self {
        self.set_property(Z_LAYER, GDValue::ZLayer(z));
        self
    }

    /// Sets the Z-order.
    #[inline(always)]
    pub fn set_z_order(mut self, z: i32) -> Self {
        self.set_property(Z_ORDER, GDValue::Int(z));
        self
    }

    /// Sets editor layer 1.
    #[inline(always)]
    pub fn editor_layer_1(mut self, l: i32) -> Self {
        self.set_property(EDITOR_LAYER_1, GDValue::Int(l));
        self
    }

    /// Sets editor layer 2.
    #[inline(always)]
    pub fn editor_layer_2(mut self, l: i32) -> Self {
        self.set_property(EDITOR_LAYER_2, GDValue::Int(l));
        self
    }

    /// Sets touch-triggerable flag.
    #[inline(always)]
    pub fn touchable(mut self, v: bool) -> Self {
        self.set_property(TOUCH_TRIGGERABLE, GDValue::Bool(v));
        self
    }

    /// Sets spawn-triggerable flag.
    #[inline(always)]
    pub fn spawnable(mut self, v: bool) -> Self {
        self.set_property(SPAWN_TRIGGERABLE, GDValue::Bool(v));
        self
    }

    /// Sets multi-triggerable flag.
    #[inline(always)]
    pub fn multitrigger(mut self, v: bool) -> Self {
        self.set_property(MULTITRIGGERABLE, GDValue::Bool(v));
        self
    }

    /// Sets the enter effect channel.
    #[inline(always)]
    pub fn set_enter_channel(mut self, ch: i32) -> Self {
        self.set_property(ENTER_EFFECT_CHANNEL, GDValue::Int(ch));
        self
    }

    /// Sets the material ID.
    #[inline(always)]
    pub fn set_material_id(mut self, id: i32) -> Self {
        self.set_property(OBJECT_MATERIAL, GDValue::Int(id));
        self
    }

    /// Sets the material control ID.
    #[inline(always)]
    pub fn set_control_id(mut self, id: i32) -> Self {
        self.set_property(MATERIAL_CONTROL_ID, GDValue::Int(id));
        self
    }

    // boolean attribute setters — each just writes 1/0 to its property ID
    #[inline(always)] pub fn dont_fade(mut self, v: bool) -> Self          { self.set_property(DONT_FADE, GDValue::Bool(v)); self }
    #[inline(always)] pub fn dont_enter(mut self, v: bool) -> Self         { self.set_property(DONT_ENTER, GDValue::Bool(v)); self }
    #[inline(always)] pub fn no_effects(mut self, v: bool) -> Self         { self.set_property(NO_OBJECT_EFFECTS, GDValue::Bool(v)); self }
    #[inline(always)] pub fn is_group_parent(mut self, v: bool) -> Self    { self.set_property(IS_GROUP_PARENT, GDValue::Bool(v)); self }
    #[inline(always)] pub fn is_area_parent(mut self, v: bool) -> Self     { self.set_property(IS_AREA_PARENT, GDValue::Bool(v)); self }
    #[inline(always)] pub fn dont_boost_x(mut self, v: bool) -> Self       { self.set_property(DONT_BOOST_X, GDValue::Bool(v)); self }
    #[inline(always)] pub fn dont_boost_y(mut self, v: bool) -> Self       { self.set_property(DONT_BOOST_Y, GDValue::Bool(v)); self }
    #[inline(always)] pub fn high_detail(mut self, v: bool) -> Self        { self.set_property(IS_HIGH_DETAIL, GDValue::Bool(v)); self }
    #[inline(always)] pub fn no_touch(mut self, v: bool) -> Self           { self.set_property(NO_TOUCH, GDValue::Bool(v)); self }
    #[inline(always)] pub fn passable(mut self, v: bool) -> Self           { self.set_property(PASSABLE, GDValue::Bool(v)); self }
    #[inline(always)] pub fn hidden(mut self, v: bool) -> Self             { self.set_property(HIDDEN, GDValue::Bool(v)); self }
    #[inline(always)] pub fn non_stick_x(mut self, v: bool) -> Self        { self.set_property(NONSTICK_X, GDValue::Bool(v)); self }
    #[inline(always)] pub fn non_stick_y(mut self, v: bool) -> Self        { self.set_property(NONSTICK_Y, GDValue::Bool(v)); self }
    #[inline(always)] pub fn extra_sticky(mut self, v: bool) -> Self       { self.set_property(EXTRA_STICKY, GDValue::Bool(v)); self }
    #[inline(always)] pub fn extended_collision(mut self, v: bool) -> Self { self.set_property(HAS_EXTENDED_COLLISION, GDValue::Bool(v)); self }
    #[inline(always)] pub fn is_ice_block(mut self, v: bool) -> Self       { self.set_property(IS_ICE_BLOCK, GDValue::Bool(v)); self }
    #[inline(always)] pub fn grip_slope(mut self, v: bool) -> Self         { self.set_property(GRIP_SLOPE, GDValue::Bool(v)); self }
    #[inline(always)] pub fn no_glow(mut self, v: bool) -> Self            { self.set_property(NO_GLOW, GDValue::Bool(v)); self }
    #[inline(always)] pub fn no_particles(mut self, v: bool) -> Self       { self.set_property(NO_PARTICLES, GDValue::Bool(v)); self }
    #[inline(always)] pub fn scale_stick(mut self, v: bool) -> Self        { self.set_property(SCALE_STICK, GDValue::Bool(v)); self }
    #[inline(always)] pub fn no_audio_scale(mut self, v: bool) -> Self     { self.set_property(NO_AUDIO_SCALE, GDValue::Bool(v)); self }
    #[inline(always)] pub fn single_ptouch(mut self, v: bool) -> Self      { self.set_property(SINGLE_PLAYER_TOUCH, GDValue::Bool(v)); self }
    #[inline(always)] pub fn center_effect(mut self, v: bool) -> Self      { self.set_property(CENTER_EFFECT, GDValue::Bool(v)); self }
    #[inline(always)] pub fn reverse(mut self, v: bool) -> Self            { self.set_property(REVERSES_GAMEPLAY, GDValue::Bool(v)); self }

    /// Returns this object as a GD property string.
    pub fn to_string(&self) -> String {
        let mut properties_string = String::with_capacity(self.properties.len() * 8);
        for (idx, val) in self.properties.iter() {
            // Skip false bools — GD treats absence as false, writing them
            // pollutes the output and changes round-trip byte counts.
            if let GDValue::Bool(false) = val {
                continue;
            }
            // PARENT_GROUPS is emitted as a side-effect of the GROUPS entry;
            // skip it here to avoid double-emit.
            if *idx == PARENT_GROUPS {
                continue;
            }

            let (pref, id) = if *idx < 10_000 {
                ("", *idx)
            } else {
                ("kA", idx - 10_000)
            };
            write!(properties_string, ",{pref}{id},{val}").unwrap();

            // After emitting GROUPS, emit PARENT_GROUPS if any parent groups exist.
            if *idx == GROUPS {
                if let GDValue::GroupList(v) = val {
                    let mut i_buf = itoa::Buffer::new();
                    let mut parent_str = String::new();
                    for g in v.iter().filter(|g| matches!(g, Group::Parent(_))) {
                        if !parent_str.is_empty() { parent_str.push('.'); }
                        parent_str.push_str(i_buf.format(g.id()));
                    }
                    if !parent_str.is_empty() {
                        write!(properties_string, ",{PARENT_GROUPS},{parent_str}").unwrap();
                    }
                }
            }
        }
        (format!("1,{}{properties_string}", self.id).replace("\"", "")) + ";"
    }

    pub fn name(&self) -> String {
        match OBJECT_NAMES.iter().find(|&o| o.0 == self.id) {
            Some(entry) => entry.1.to_string(),
            None        => format!("Object {}", self.id),
        }
    }

    /// Creates a bare `GDObject` with the given ID and no properties.
    /// Prefer [`GDObject::from_id`] when you want the correct GD editor defaults.
    #[inline(always)]
    pub fn new(id: i32) -> Self {
        GDObject { id, properties: vec![] }
    }

    /// Creates a `GDObject` pre-seeded with the GD editor defaults for the given ID.
    /// Returns a bare object (same as `new`) if no default string exists for that ID.
    /// Mutate the returned object with the builder setters (`pos`, `groups`, etc.).
    pub fn from_id(id: i32) -> Self {
        match lookup::OBJECT_DEFAULTS.get(&id) {
            Some(default_str) => GDObject::parse_str(default_str),
            None              => GDObject::new(id),
        }
    }

    /// Fills in any missing properties from the GD editor defaults for this object's ID.
    /// Properties already set on `self` are never overwritten.
    /// No-op if no default entry exists for this ID.
    pub fn apply_defaults(&mut self) {
        if let Some(default_str) = lookup::OBJECT_DEFAULTS.get(&self.id) {
            let base = GDObject::parse_str(default_str);
            for (k, v) in base.properties {
                if self.properties.binary_search_by_key(&k, |t| t.0).is_err() {
                    let idx = self.properties.partition_point(|(ek, _)| ek < &k);
                    self.properties.insert(idx, (k, v));
                }
            }
        }
    }
}

/// Group ID container for regular and parent groups
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Group {
    Regular(i16),
    Parent(i16),
}

impl Ord for Group {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        match self.id().cmp(&other.id()) {
            std::cmp::Ordering::Equal => self.get_type().cmp(&other.get_type()),
            o => o,
        }
    }
}

impl PartialOrd for Group {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
/// Group type enum
pub enum GroupType {
    Regular,
    Parent,
}

impl Ord for GroupType {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        if self == other {
            std::cmp::Ordering::Equal
        } else if *self == Self::Regular {
            std::cmp::Ordering::Greater
        } else {
            std::cmp::Ordering::Less
        }
    }
}

impl PartialOrd for GroupType {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Group {
    pub fn id(&self) -> i16 {
        match self {
            Self::Regular(id) => *id,
            Self::Parent(id) => *id,
        }
    }
    pub fn get_type(&self) -> GroupType {
        match self {
            Group::Parent(_) => GroupType::Parent,
            Group::Regular(_) => GroupType::Regular,
        }
    }
}

impl From<i16> for Group {
    fn from(value: i16) -> Self {
        Self::Regular(value)
    }
}
