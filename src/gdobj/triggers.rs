//! This file contains constructors for trigger objects.
//! # ⚠️ Warning
//! **This file is incomplete. More triggers will be added in the future.**

use crate::gdobj::{
    Anim, ColourChannel, Event, ExtraID2, GDObject, GDValue, Item, MoveEasing,
    ids::{
        objects::{
            BG_EFFECT_OFF, BG_EFFECT_ON, BG_SPEED_CONFIG, CAMERA_GUIDE, COLLISION_BLOCK,
            COLLISION_STATE_BLOCK, COUNTER, DISABLE_PLAYER_TRAIL, ENABLE_PLAYER_TRAIL,
            MG_SPEED_CONFIG, START_POS, TOGGLE_BLOCK, TRIGGER_ADVANCED_RANDOM, TRIGGER_ANIMATE,
            TRIGGER_CAMERA_ZOOM, TRIGGER_COLLISION, TRIGGER_COLOUR, TRIGGER_COUNT, TRIGGER_END,
            TRIGGER_EVENT, TRIGGER_FOLLOW, TRIGGER_FOLLOW_PLAYER_Y, TRIGGER_GRAVITY,
            TRIGGER_ITEM_COMPARE, TRIGGER_ITEM_EDIT, TRIGGER_LINK_VISIBLE,
            TRIGGER_MIDDLEGROUND_CONFIG, TRIGGER_MOVE, TRIGGER_ON_DEATH, TRIGGER_PERSISTENT_ITEM,
            TRIGGER_PLAYER_CONTROL, TRIGGER_PULSE, TRIGGER_RANDOM, TRIGGER_RESET_GROUP,
            TRIGGER_REVERSE_GAMEPLAY, TRIGGER_ROTATION, TRIGGER_SCALE, TRIGGER_SHAKE,
            TRIGGER_SPAWN, TRIGGER_SPAWN_PARTICLE, TRIGGER_STOP, TRIGGER_TIME,
            TRIGGER_TIME_CONTROL, TRIGGER_TIME_EVENT, TRIGGER_TIME_WARP, TRIGGER_TOGGLE, UI_CONFIG,
        },
        properties::{
            ACTIVATE_GROUP, ANIMATION_ID, BLENDING_ENABLED, BLUE, CAMERA_GUIDE_PREVIEW_OPACITY,
            CAMERA_ZOOM, CENTER_GROUP_ID, CLAIM_TOUCH, COLOUR_CHANNEL, COMPARE_OPERATOR,
            CONTROLLING_PLAYER_1, CONTROLLING_PLAYER_2, CONTROLLING_TARGET_PLAYER,
            COPY_COLOUR_FROM_CHANNEL, COPY_COLOUR_SPECS, COPY_OPACITY, COUNTER_ALIGNMENT,
            DIRECTIONAL_MODE_DISTANCE, DIRECTIONAL_MOVE_MODE, DISABLE_PREVIEW, DIV_BY_VALUE_X,
            DIV_BY_VALUE_Y, DONT_OVERRIDE, DURATION_GROUP_TRIGGER_CHANCE, DYNAMIC_BLOCK,
            DYNAMIC_MOVE, EASING_RATE, ENTEREXIT_TRANSITION_CONFIG, EVENT_EXTRA_ID,
            EVENT_EXTRA_ID_2, EVENT_LISTENERS, EXCLUSIVE_PULSE_MODE, FIRST_ITEM_TYPE,
            FOLLOW_CAMERAS_X_MOVEMENT, FOLLOW_CAMERAS_Y_MOVEMENT, FOLLOW_DELAY, FOLLOW_OFFSET,
            FOLLOW_PLAYERS_X_MOVEMENT, FOLLOW_PLAYERS_Y_MOVEMENT, FOLLOW_SPEED, GRAVITY, GREEN,
            IGNORE_TIMEWARP, INPUT_ITEM_1, INPUT_ITEM_2, INSTANT_END, IS_DISABLED, IS_INTERACTABLE,
            IS_TIMER, LEFT_OPERATOR, LEFT_ROUND_MODE, LEFT_SIGN_MODE, LOCK_OBJECT_ROTATION,
            MATCH_ROTATION_OF_SPAWNED_PARTICLES, MAX_FOLLOW_SPEED, MAXX_ID, MAXY_ID, MINX_ID,
            MINY_ID, MODIFIER, MOVE_EASING, MOVE_UNITS_X, MOVE_UNITS_Y, MULTI_ACTIVATE,
            MULTIACTIVATABLE_TIME_EVENT, NEW_X_SCALE, NEW_Y_SCALE, NO_END_EFFECTS,
            NO_END_SOUND_EFFECTS, NO_LEGACY_HSV, ONLY_MOVE, OPACITY, PAUSE_AT_TARGET_TIME,
            PULSE_DETAIL_COLOUR_ONLY, PULSE_FADE_IN_TIME, PULSE_FADE_OUT_TIME, PULSE_GROUP,
            PULSE_HOLD_TIME, PULSE_MAIN_COLOUR_ONLY, RANDOM_PROBABLITIES_LIST, RED,
            RELATIVE_ROTATION, RELATIVE_SCALE, RESET_CAMERA, RESET_ITEM_TO_0, RESET_REMAP,
            REVERSE_GAMEPLAY, RIGHT_OPERATOR, RIGHT_ROUND_MODE, RIGHT_SIGN_MODE, ROTATE_DEGREES,
            ROTATE_GAMEPLAY, ROTATE_X360, ROTATION_OF_SPAWNED_PARTICLES, ROTATION_OFFSET,
            ROTATION_TARGET_ID, ROTATION_VARIATION_OF_SPAWNED_PARTICLES,
            SCALE_OF_SPAWNED_PARTICLES, SCALE_VARIATION_OF_SPAWNED_PARTICLES, SECOND_ITEM_TYPE,
            SECOND_MODIFIER, SECONDS_ONLY, SET_PERSISTENT_ITEM, SHAKE_INTERVAL, SHAKE_STRENGTH,
            SILENT_MOVE, SMALL_STEP, SPAWN_DELAY, SPAWN_DELAY_VARIATION, SPAWN_ONLY, SPAWN_ORDERED,
            SPECIAL_COUNTER_MODE, START_PAUSED_TIMER, START_TIME, STARTING_GAMEMODE,
            STARTING_IN_DUAL_MODE, STARTING_IN_MINI_MODE, STARTING_IN_MIRROR_MODE, STARTING_SPEED,
            STOP_MODE, STOP_PLAYER_JUMP, STOP_PLAYER_MOVEMENT, STOP_PLAYER_ROTATION,
            STOP_PLAYER_SLIDING, STOP_TIME_COUNTER, TARGET_ALL_PERSISTENT_ITEMS, TARGET_CHANNEL,
            TARGET_COUNT, TARGET_ITEM, TARGET_ITEM_2, TARGET_ITEM_TYPE, TARGET_MOVE_MODE,
            TARGET_MOVE_MODE_AXIS_LOCK, TARGET_ORDER, TARGET_TIME, TARGET_TRANSITION_CHANNEL,
            TIME_VALUE_MULTIPLER, TIMER, TIMEWARP_AMOUNT, TOLERANCE, TRIGGER_ON_EXIT,
            USE_CONTROL_ID, USING_PLAYER_COLOUR_1, USING_PLAYER_COLOUR_2, X_MOVEMENT_MULTIPLIER,
            X_OFFSET_OF_SPAWNED_PARTICLES, X_OFFSET_VARIATION_OF_SPAWNED_PARTICLES,
            X_REFERENCE_IS_RELATIVE, X_REFERENCE_POSITION, XAXIS_FOLLOW_MOD, Y_MOVEMENT_MULTIPLIER,
            Y_OFFSET_OF_SPAWNED_PARTICLES, Y_OFFSET_VARIATION_OF_SPAWNED_PARTICLES,
            Y_REFERENCE_IS_RELATIVE, Y_REFERENCE_POSITION, YAXIS_FOLLOW_MOD,
        },
    },
};

/// Enum for move targets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MoveTarget {
    Group(i16),
    Player1,
    Player2,
}

/// Enum for the GD gamemodes corresponding to their internal values
#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Gamemode {
    Cube = 0,
    Ship = 1,
    Ball = 2,
    Ufo = 3,
    Wave = 4,
    Robot = 5,
    Spider = 6,
    Swing = 7,
}

/// Enum for stop trigger modes
#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StopMode {
    Stop = 0,
    Pause = 1,
    Resume = 2,
}

/// Enum for item alignments
#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ItemAlign {
    Center = 0,
    Left = 1,
    Right = 2,
}

/// Enum for transition object enter/exit config
#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TransitionMode {
    Both = 0,
    Enter = 1,
    Exit = 2,
}

/// Enum for transition object type (from top, from bottom, etc.)
#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum TransitionType {
    Fade = 22,
    FromBottom = 23,
    FromTop = 24,
    FromLeft = 25,
    FromRight = 26,
    ScaleIn = 27,
    ScaleOut = 28,
    Random = 55,
    AwayToLeft = 56,
    AwayToRight = 57,
    AwayFromMiddle = 58,
    TowardsMiddle = 59,
    #[default]
    None = 1915,
}

/// Enum for item operators
#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Op {
    Set = 0,
    Add = 1,
    Sub = 2,
    Mul = 3,
    Div = 4,
}

/// Enum for item comparison operators
#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CompareOp {
    Equals = 0,
    Greater = 1,
    GreaterOrEquals = 2,
    Less = 3,
    LessOrEquals = 4,
    NotEquals = 5,
}

/// Enum for item round modes
#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RoundMode {
    None = 0,
    Nearest = 1,
    Floor = 2,
    Ceiling = 3,
}

/// Enum for item sign modes
#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SignMode {
    None = 0,
    Absolute = 1,
    Negative = 2,
}

/// Enum for target player in gravity trigger
#[repr(u16)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TargetPlayer {
    Player1 = 138,
    Player2 = 200,
    PlayerTarget = 201,
}

/// Enum for move mode setting. See structs [`DefaultMove`], [`TargetMove`], and [`DirectionalMove`]
#[derive(Debug, Clone, PartialEq)]
pub enum MoveMode {
    Default(DefaultMove),
    Targeting(TargetMove),
    Directional(DirectionalMove),
}

/// Enum for lock config: player or camera
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MoveLock {
    Player,
    Camera,
}

/// Enum for relative UI reference position
#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum UIReferencePos {
    Auto = 1,
    Center = 2,
    Left = 3,
    Right = 4,
}

/// Config struct for default movement
/// # Fields
/// * `dx`: Units to move in x-axis. Used as multiplier of player/camera movement if `x_lock` is used
/// * `dy`: Units to move in y-axis. Used as multiplier of player/camera movement if `y_lock` is used
/// * `x_lock`: Optional lock on x movement which allows the object to move relative to either the player or the camera
/// * `y_lock`: Optional lock on y movement which allows the object to move relative to either the player or the camera
#[derive(Debug, Clone, PartialEq)]
pub struct DefaultMove {
    pub dx: f64,
    pub dy: f64,
    pub x_lock: Option<MoveLock>,
    pub y_lock: Option<MoveLock>,
}

/// Config struct for moving to a specific target.
/// # Fields
/// * `target_group_id`: Group that will be moved to. Use `POS_PLAYER1` and `POS_PLAYER2` consts to specify moving to one of the players.
/// * `center_group_id`: (Optional) The objects that represent the center of the group that is moving
/// * `axis_only`: Optional axis restriction. Use constants `MOVE_X_ONLY` and `MOVE_Y_ONLY` to specify axis.
#[derive(Debug, Clone, PartialEq)]
pub struct TargetMove {
    pub target_group_id: MoveTarget,
    pub center_group_id: Option<i16>,
    pub axis_only: Option<AxisOnlyMove>,
}

#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AxisOnlyMove {
    X = 1,
    Y = 2,
}

/// Config struct for moving to a specific target.
/// # Fields
/// * `target_group_id`: Group that will be moved to. Use `POS_PLAYER1` and `POS_PLAYER2` consts to specify moving to one of the players.
/// * `center_group_id`: (Optional) The objects that represent the center of the group that is moving
/// * `distance`: Distance in units to move in the direction of the target objects.
#[derive(Debug, Clone, PartialEq)]
pub struct DirectionalMove {
    pub target_group_id: MoveTarget,
    pub center_group_id: Option<i16>,
    pub distance: i32,
}

/// Enum for starting speed in a startpos
#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StartingSpeed {
    X0Point5 = 1,
    X1 = 0,
    X2 = 2,
    X3 = 3,
    X4 = 4,
}

/// Config struct for HSV colour settings
#[derive(Debug, Clone, PartialEq)]
pub struct HSVColour {
    pub hue_shift: i32,
    pub saturation_mult: f64,
    pub brightness_mult: f64,
    pub static_sat_scalar: bool,
    pub static_bright_scalar: bool,
}

impl std::fmt::Display for HSVColour {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}a{}a{}a{}a{}",
            self.hue_shift,
            self.saturation_mult,
            self.brightness_mult,
            if self.static_sat_scalar { "1" } else { "0" },
            if self.static_bright_scalar { "1" } else { "0" }
        )
    }
}

/// Enum for target of pulse
#[derive(Debug, Clone, PartialEq)]
pub enum PulseTarget {
    Group(PulseGroup),
    Channel(PulseChannel),
}

/// Config struct for channel pulses
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PulseChannel {
    pub channel_id: i16,
}

/// Config struct for group pulses
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PulseGroup {
    pub group_id: i16,
    pub main_colour_only: bool,
    pub detail_colour_only: bool,
}

pub enum PulseMode {
    Colour(PulseColour),
    HSV(PulseHSV),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PulseColour {
    pub red: u8,
    pub green: u8,
    pub blue: u8,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PulseHSV {
    pub hsv_config: HSVColour,
    pub use_static_hsv: bool,
    pub colour_id: ColourChannel,
}

impl std::fmt::Display for PulseHSV {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.hsv_config)
    }
}

/// Config struct for copy colour options
#[derive(Debug, Clone, PartialEq)]
pub struct CopyColourConfig {
    pub original_ch: ColourChannel,
    pub hsv_config: HSVColour,
    pub use_legacy_hsv: bool,
    pub copy_opacity: bool,
}

/// Enum for rotation configs
#[derive(Debug, Clone, PartialEq)]
pub enum RotationMode {
    Default(RotationNormal),
    Aim(RotationAim),
    Follow(RotationAim),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RotationNormal {
    pub degrees: f64,
    pub x360: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RotationPlayerTarget {
    Player1,
    Player2,
}

/// Config struct for aim mode rotation
/// # Fields
/// * `aim_target`: Group around which to rotate
/// * `rot_offset`: Rotation offset of the rotating group
/// * `player_target`: Overrides aim_target if not None, uses either P1 or P2 as the target instead.
#[derive(Debug, Clone, PartialEq)]
pub struct RotationAim {
    pub aim_target: i16,
    pub rot_offset: f64,
    pub player_target: Option<RotationPlayerTarget>,
}

/// Returns a move trigger object
///
/// # Arguments
/// * `config`: General object options, such as position and scale
/// * `move_config`: Details for the movement of the target group. See [`MoveMode`] struct
/// * `time`: Move time of group.
/// * `target_group`: Group that is moving.
/// * `silent`: Skips collision checking with the player(s) in the path of its motion. Useful for reducing lag. Collision blocks are unaffected.
/// * `dynamic`: Updates location of the target group in real time for target/directional move modes.
/// * `easing`: Optional easing and easing rate (default: 2) tuple.
pub fn move_trigger(
    move_config: MoveMode,
    time: f64,
    target_group: i16,
    silent: bool,
    dynamic: bool,
    easing: Option<(MoveEasing, f64)>,
) -> GDObject {
    let mut obj = GDObject::from_id(TRIGGER_MOVE);
    obj.set_property(TARGET_ITEM, GDValue::Group(target_group));
    obj.set_property(DURATION_GROUP_TRIGGER_CHANCE, GDValue::Float(time));
    obj.set_property(SMALL_STEP, GDValue::Bool(true));
    obj.set_property(DYNAMIC_MOVE, GDValue::Bool(dynamic));
    obj.set_property(SILENT_MOVE, GDValue::Bool(silent));

    add_easing_obj(&mut obj, easing);

    match move_config {
        MoveMode::Default(cfg) => {
            if let Some(lock) = cfg.x_lock {
                obj.set_property(match lock {
                    MoveLock::Player => FOLLOW_PLAYERS_X_MOVEMENT,
                    MoveLock::Camera => FOLLOW_CAMERAS_X_MOVEMENT,
                }, GDValue::Int(1));
                obj.set_property(X_MOVEMENT_MULTIPLIER, GDValue::Float(cfg.dx));
            } else {
                obj.set_property(MOVE_UNITS_X, GDValue::Int(cfg.dx as i32));
            }
            if let Some(lock) = cfg.y_lock {
                obj.set_property(match lock {
                    MoveLock::Player => FOLLOW_PLAYERS_Y_MOVEMENT,
                    MoveLock::Camera => FOLLOW_CAMERAS_Y_MOVEMENT,
                }, GDValue::Int(1));
                obj.set_property(Y_MOVEMENT_MULTIPLIER, GDValue::Float(cfg.dy));
            } else {
                obj.set_property(MOVE_UNITS_Y, GDValue::Int(cfg.dy as i32));
            }
        }
        MoveMode::Targeting(cfg) => {
            obj.set_property(TARGET_MOVE_MODE, GDValue::Int(1));
            if let Some(id) = cfg.center_group_id {
                obj.set_property(CENTER_GROUP_ID, GDValue::Group(id));
            }
            if let Some(axis) = cfg.axis_only {
                obj.set_property(TARGET_MOVE_MODE_AXIS_LOCK, GDValue::Int(axis as i32));
            }
            match cfg.target_group_id {
                MoveTarget::Player1 => obj.set_property(CONTROLLING_PLAYER_1, GDValue::Int(1)),
                MoveTarget::Player2 => obj.set_property(CONTROLLING_PLAYER_2, GDValue::Int(1)),
                MoveTarget::Group(id) => obj.set_property(TARGET_ITEM_2, GDValue::Group(id)),
            };
        }
        MoveMode::Directional(cfg) => {
            if let Some(id) = cfg.center_group_id {
                obj.set_property(CENTER_GROUP_ID, GDValue::Group(id));
            }
            match cfg.target_group_id {
                MoveTarget::Player1 => obj.set_property(CONTROLLING_PLAYER_1, GDValue::Int(1)),
                MoveTarget::Player2 => obj.set_property(CONTROLLING_PLAYER_2, GDValue::Int(1)),
                MoveTarget::Group(id) => obj.set_property(TARGET_ITEM_2, GDValue::Group(id)),
            };
            obj.set_property(DIRECTIONAL_MOVE_MODE, GDValue::Int(1));
            obj.set_property(DIRECTIONAL_MODE_DISTANCE, GDValue::Int(cfg.distance));
        }
    }

    obj
}

/// Returns a start pos object
///
/// # Arguments
/// * `config`: General object options, such as position and scale
/// * `start_speed`: Starting speed of player: will be clamped to closest value in `[0.5, 1.0, 2.0, 3.0, 4.0]`
/// * `starting_gamemode`: Starting gamemode; Default: Cube
/// * `starting_as_mini`: Starting as mini? Default: false
/// * `starting_as_dual`: Start as dual? Default: false
/// * `starting_mirrored`: Start as mirrored? Default: false
/// * `reset_camera`: Reset camera? Default: false
/// * `rotate_gameplay`: Rotate gameplay? Default: false
/// * `reverse_gameplay`: Reverse gameplay? Default: false
/// * `target_order`: Target order (of what, I don't know); Default: 0
/// * `target_channel`: Target channel (once again, I don't know); Default: 0
/// * `disabled`: Disabled startpos? Default: false
pub fn start_pos(
    start_speed: StartingSpeed,
    starting_gamemode: Gamemode,
    starting_as_mini: bool,
    starting_as_dual: bool,
    starting_mirrored: bool,
    reset_camera: bool,
    rotate_gameplay: bool,
    reverse_gameplay: bool,
    target_order: i32,
    target_channel: i32,
    disabled: bool,
) -> GDObject {
    let mut obj = GDObject::from_id(START_POS);
    obj.set_property(STARTING_SPEED, GDValue::Int(start_speed as i32));
    obj.set_property(STARTING_GAMEMODE, GDValue::Int(starting_gamemode as i32));
    obj.set_property(STARTING_IN_MINI_MODE, GDValue::Bool(starting_as_mini));
    obj.set_property(STARTING_IN_DUAL_MODE, GDValue::Bool(starting_as_dual));
    obj.set_property(IS_DISABLED, GDValue::Bool(disabled));
    obj.set_property(STARTING_IN_MIRROR_MODE, GDValue::Bool(starting_mirrored));
    obj.set_property(ROTATE_GAMEPLAY, GDValue::Bool(rotate_gameplay));
    obj.set_property(REVERSE_GAMEPLAY, GDValue::Bool(reverse_gameplay));
    obj.set_property(TARGET_ORDER, GDValue::Int(target_order));
    obj.set_property(TARGET_CHANNEL, GDValue::Int(target_channel));
    obj.set_property(RESET_CAMERA, GDValue::Bool(reset_camera));
    obj
}

/// Returns a colour trigger
///
/// # Arguments
/// * `config`: General object options, such as position and scale
/// * `colour`: (R, G, B) tuple of `u8`s
/// * `fade_time`: Time to fade into the colour
/// * `opacity`: Opacity of colour
/// * `blending`: Use blending?
/// * `use_player_col_1`: Use player colour 1 instead of the specified colour.
/// * `use_player_col_2`: Use player colour 2 instead of the specified colour.
/// * `copy_colour`: Optional [`CopyColourConfig`]
pub fn colour_trigger(
    colour: (u8, u8, u8),
    channel: ColourChannel,
    fade_time: f64,
    opacity: f64,
    blending: bool,
    use_player_col_1: bool,
    use_player_col_2: bool,
    copy_colour: Option<CopyColourConfig>,
) -> GDObject {
    let mut obj = GDObject::from_id(TRIGGER_COLOUR);
    obj.set_property(RED, GDValue::Int(colour.0 as i32));
    obj.set_property(GREEN, GDValue::Int(colour.1 as i32));
    obj.set_property(BLUE, GDValue::Int(colour.2 as i32));
    obj.set_property(DURATION_GROUP_TRIGGER_CHANCE, GDValue::Float(fade_time));
    obj.set_property(USING_PLAYER_COLOUR_1, GDValue::Bool(use_player_col_1));
    obj.set_property(USING_PLAYER_COLOUR_2, GDValue::Bool(use_player_col_2));
    obj.set_property(COLOUR_CHANNEL, GDValue::Int(channel.as_i32()));
    obj.set_property(OPACITY, GDValue::Float(opacity));
    obj.set_property(BLENDING_ENABLED, GDValue::Bool(blending));
    if let Some(cc) = copy_colour {
        let cfg_string = cc.hsv_config.to_string();
        if !cc.use_legacy_hsv {
            obj.set_property(NO_LEGACY_HSV, GDValue::Bool(true));
        }
        obj.set_property(COPY_OPACITY, GDValue::Bool(cc.copy_opacity));
        obj.set_property(COPY_COLOUR_SPECS, GDValue::String(cfg_string));
        obj.set_property(COPY_COLOUR_FROM_CHANNEL, GDValue::ColourChannel(channel));
    }
    obj
}

/// Returns a pulse trigger
///
/// # Arguments
/// * `config`: General object options, such as position and scale
/// * `pulse_fade_in_time`: fade-in time of the pulse in seconds  
/// * `pulse_hold_time`: gold time of the pulse in seconds  
/// * `pulse_fade_out_time`: fade-out time of the pulse in seconds  
/// * `exclusive_pulse`: disable all other pulses of the same ID when this trigger is activated
/// * `pulse_target`: Target group/channel of pulse. See [`PulseTarget`]
/// * `pulse_mode`: Colour settings of this pulse. See [`PulseMode`]
pub fn pulse_trigger(
    pulse_fade_in_time: f64,
    pulse_hold_time: f64,
    pulse_fade_out_time: f64,
    exclusive_pulse: bool,
    pulse_target: PulseTarget,
    pulse_mode: PulseMode,
) -> GDObject {
    let mut obj = GDObject::from_id(TRIGGER_PULSE);
    obj.set_property(PULSE_FADE_IN_TIME, GDValue::Float(pulse_fade_in_time));
    obj.set_property(PULSE_HOLD_TIME, GDValue::Float(pulse_hold_time));
    obj.set_property(PULSE_FADE_OUT_TIME, GDValue::Float(pulse_fade_out_time));
    obj.set_property(EXCLUSIVE_PULSE_MODE, GDValue::Bool(exclusive_pulse));
    match pulse_target {
        PulseTarget::Channel(c) => obj.set_property(TARGET_ITEM, GDValue::Group(c.channel_id)),
        PulseTarget::Group(g) => {
            obj.set_property(PULSE_DETAIL_COLOUR_ONLY, GDValue::Bool(g.detail_colour_only));
            obj.set_property(PULSE_MAIN_COLOUR_ONLY, GDValue::Bool(g.main_colour_only));
            obj.set_property(PULSE_GROUP, GDValue::Group(g.group_id));
        }
    }
    match pulse_mode {
        PulseMode::Colour(c) => {
            obj.set_property(RED, GDValue::Int(c.red as i32));
            obj.set_property(GREEN, GDValue::Int(c.green as i32));
            obj.set_property(BLUE, GDValue::Int(c.blue as i32));
        }
        PulseMode::HSV(h) => {
            obj.set_property(NO_LEGACY_HSV, GDValue::Bool(h.use_static_hsv));
            obj.set_property(COPY_COLOUR_SPECS, GDValue::String(h.to_string()));
            obj.set_property(COPY_COLOUR_FROM_CHANNEL, GDValue::ColourChannel(h.colour_id));
        }
    }
    obj
}

/// Returns a stop trigger
/// # Arguments
/// * `config`: General object options, such as position and scale
/// * `target_group`: Target group to stop/pause/resume
/// * `stop_mode`: Stop mode (see [`StopMode`] struct)
/// * `use_control_id`: Only stops certain triggers within a group if enabled.
#[inline(always)]
pub fn stop_trigger(
    target_group: i16,
    stop_mode: StopMode,
    use_control_id: bool,
) -> GDObject {
    let mut obj = GDObject::from_id(TRIGGER_STOP);
    obj.set_property(TARGET_ITEM, GDValue::Group(target_group));
    obj.set_property(USE_CONTROL_ID, GDValue::Bool(use_control_id));
    obj.set_property(STOP_MODE, GDValue::Int(stop_mode as i32));
    obj
}

/// Returns an alpha trigger
///
/// # Arguments
/// * `config`: General object options, such as position and scale
/// * `target_group`: Target group to stop/pause/resume
/// * `opacity`: Opacity to set group at
/// * `fade_time`: Time to fade to the opacity
#[inline(always)]
pub fn alpha_trigger(
    target_group: i16,
    opacity: f64,
    fade_time: f64,
) -> GDObject {
    let mut obj = GDObject::from_id(1007);
    obj.set_property(DURATION_GROUP_TRIGGER_CHANCE, GDValue::Float(fade_time));
    obj.set_property(OPACITY, GDValue::Float(opacity));
    obj.set_property(TARGET_ITEM, GDValue::Group(target_group));
    obj
}

/// Returns a toggle trigger
///
/// # Arguments
/// * `config`: General object options, such as position and scale
/// * `target_group`: Target group to stop/pause/resume
/// * `activate_group`: Active group instead of deactivating?
#[inline(always)]
pub fn toggle_trigger(target_group: i16, activate_group: bool) -> GDObject {
    let mut obj = GDObject::from_id(TRIGGER_TOGGLE);
    obj.set_property(TARGET_ITEM, GDValue::Group(target_group));
    obj.set_property(ACTIVATE_GROUP, GDValue::Bool(activate_group));
    obj
}

/// Returns a transition object
/// # Arguments
/// * `config`: General object options, such as position and scale
/// * `transition`: Type of transition. See [`TransitionType`] struct
/// * `mode`: Mode for transition (enter/exit only). See [`TransitionMode`] struct
/// * `target_channel`: Optional target channel argument which specifies a channel for this transition.
pub fn transition_object(
    transition: TransitionType,
    mode: TransitionMode,
    target_channel: Option<i32>,
) -> GDObject {
    let mut obj = GDObject::from_id(transition as i32);
    if mode != TransitionMode::Both {
        obj.set_property(ENTEREXIT_TRANSITION_CONFIG, GDValue::Int(mode as i32));
    }
    if let Some(channel) = target_channel {
        obj.set_property(TARGET_TRANSITION_CHANNEL, GDValue::Int(channel));
    }
    obj
}

// misc stuff

/// Returns a reverse gameplay trigger
/// # Arguments
/// * `config`: General object options, such as position and scale
#[inline(always)]
pub fn reverse_gameplay() -> GDObject {
    GDObject::from_id(TRIGGER_REVERSE_GAMEPLAY)
}

/// Returns a link visible trigger
/// # Arguments
/// * `config`: General object options, such as position and scale
/// * `target_group`: group that is linked visibly
#[inline(always)]
pub fn link_visible(target_group: i16) -> GDObject {
    let mut obj = GDObject::from_id(TRIGGER_LINK_VISIBLE);
    obj.set_property(TARGET_ITEM, GDValue::Group(target_group));
    obj
}

/// Returns a timewarp trigger
/// # Arguments
/// * `config`: General object options, such as position and scale
/// * `time_scale`: How much to speed up/slow down time by. 1.0 is the default
#[inline(always)]
pub fn timewarp(time_scale: f64) -> GDObject {
    let mut obj = GDObject::from_id(TRIGGER_TIME_WARP);
    obj.set_property(TIMEWARP_AMOUNT, GDValue::Float(time_scale));
    obj
}

/// Returns a trigger that shows the player
/// # Arguments
/// * `config`: General object options, such as position and scale
#[inline(always)]
pub fn show_player() -> GDObject {
    GDObject::from_id(1613)
}

/// Returns a trigger that hides the player
/// # Arguments
/// * `config`: General object options, such as position and scale
#[inline(always)]
pub fn hide_player() -> GDObject {
    GDObject::from_id(1612)
}

/// Returns a trigger that shows the player trail
/// # Arguments
/// * `config`: General object options, such as position and scale
#[inline(always)]
pub fn show_player_trail() -> GDObject {
    GDObject::from_id(ENABLE_PLAYER_TRAIL)
}

/// Returns a trigger that hides the player trail
/// # Arguments
/// * `config`: General object options, such as position and scale\
#[inline(always)]
pub fn hide_player_trail() -> GDObject {
    GDObject::from_id(DISABLE_PLAYER_TRAIL)
}

/// Returns a trigger that enables the background effect
/// # Arguments
/// * `config`: General object options, such as position and scale
#[inline(always)]
pub fn bg_effect_on() -> GDObject {
    GDObject::from_id(BG_EFFECT_ON)
}

/// Returns a trigger that disables the background effect
/// # Arguments
/// * `config`: General object options, such as position and scale
#[inline(always)]
pub fn bg_effect_off() -> GDObject {
    GDObject::from_id(BG_EFFECT_OFF)
}

/// Returns a group reset trigger
/// # Arguments
/// * `config`: General object options, such as position and scale
/// * `target_group`: group that is to be reset
#[inline(always)]
pub fn group_reset(target_group: i16) -> GDObject {
    let mut obj = GDObject::from_id(TRIGGER_RESET_GROUP);
    obj.set_property(TARGET_ITEM, GDValue::Group(target_group));
    obj
}

/// Returns a shake trigger
/// # Arguments
/// * `config`: General object options, such as position and scale
/// * `strength`: Strength of shake
/// * `interval`: Interval in seconds between each shake
/// * `duration`: Total duration of shaking
#[inline(always)]
pub fn shake_trigger(
    strength: i32,
    interval: f64,
    duration: f64,
) -> GDObject {
    let mut obj = GDObject::from_id(TRIGGER_SHAKE);
    obj.set_property(SHAKE_STRENGTH, GDValue::Int(strength));
    obj.set_property(SHAKE_INTERVAL, GDValue::Float(interval));
    obj.set_property(DURATION_GROUP_TRIGGER_CHANCE, GDValue::Float(duration));
    obj
}

/// Returns a background speed config trigger
/// # Arguments
/// * `config`: General object options, such as position and scale
/// * `mod_x`: X-axis speed of BG in terms of player speed. Default is 0.3
/// * `mod_y`: Y-axis speed of BG in terms of player speed. Default is 0.5
#[inline(always)]
pub fn bg_speed(mod_x: f64, mod_y: f64) -> GDObject {
    let mut obj = GDObject::from_id(BG_SPEED_CONFIG);
    obj.set_property(X_MOVEMENT_MULTIPLIER, GDValue::Float(mod_x));
    obj.set_property(Y_MOVEMENT_MULTIPLIER, GDValue::Float(mod_y));
    obj
}

/// Returns a middleground speed config trigger
/// # Arguments
/// * `config`: General object options, such as position and scale
/// * `mod_x`: X-axis speed of MG in terms of player speed. Default is 0.3
/// * `mod_y`: Y-axis speed of MG in terms of player speed. Default is 0.5
#[inline(always)]
pub fn mg_speed(mod_x: f64, mod_y: f64) -> GDObject {
    let mut obj = GDObject::from_id(MG_SPEED_CONFIG);
    obj.set_property(X_MOVEMENT_MULTIPLIER, GDValue::Float(mod_x));
    obj.set_property(Y_MOVEMENT_MULTIPLIER, GDValue::Float(mod_y));
    obj
}

/// Returns a player control trigger
/// # Arguments
/// * `config`: General object options, such as position and scale
/// * `p1`: Enables these controls for player 1
/// * `p2`: Enables these controls for player 2
/// * `stop_jump`: Cancel's the player's current jump
/// * `stop_move`: Stops the player from moving
/// * `stop_rotation`: Stops the player's rotation
/// * `stop_slide`: Stops the player from sliding after a force
#[inline(always)]
pub fn player_control(
    p1: bool,
    p2: bool,
    stop_jump: bool,
    stop_move: bool,
    stop_rotation: bool,
    stop_slide: bool,
) -> GDObject {
    let mut obj = GDObject::from_id(TRIGGER_PLAYER_CONTROL);
    obj.set_property(CONTROLLING_PLAYER_1, GDValue::Bool(p1));
    obj.set_property(CONTROLLING_PLAYER_2, GDValue::Bool(p2));
    obj.set_property(STOP_PLAYER_JUMP, GDValue::Bool(stop_jump));
    obj.set_property(STOP_PLAYER_MOVEMENT, GDValue::Bool(stop_move));
    obj.set_property(STOP_PLAYER_ROTATION, GDValue::Bool(stop_rotation));
    obj.set_property(STOP_PLAYER_SLIDING, GDValue::Bool(stop_slide));
    obj
}

/// Returns a gravity trigger
/// # Arguments
/// * `config`: General object options, such as position and scale
/// * `gravity`: how much gravity.
/// * `target_player`: (Optional) Player target for this gravity trigger
pub fn gravity_trigger(
    gravity: f64,
    target_player: Option<TargetPlayer>,
) -> GDObject {
    let mut obj = GDObject::from_id(TRIGGER_GRAVITY);
    obj.set_property(GRAVITY, GDValue::Float(gravity));
    if let Some(player) = target_player {
        obj.set_property(player as u16, GDValue::Bool(true));
    }
    obj
}

/// Returns an end trigger
/// # Arguments
/// * `config`: General object options, such as position and scale
/// * `spawn_id`: Optional group to spawn once this trigger is activated
/// * `target_pos`: Optional target end position group
/// * `no_effects`: Disables visual end effects
/// * `instant`: Teleoprts the player instead of doing the default end pull animation
/// * `no_sfx`: Disables end sound effects
pub fn end_trigger(
    spawn_id: Option<i16>,
    target_pos: Option<i16>,
    no_effects: bool,
    instant: bool,
    no_sfx: bool,
) -> GDObject {
    let mut obj = GDObject::from_id(TRIGGER_END);
    obj.set_property(NO_END_EFFECTS, GDValue::Bool(no_effects));
    obj.set_property(INSTANT_END, GDValue::Bool(instant));
    obj.set_property(NO_END_SOUND_EFFECTS, GDValue::Bool(no_sfx));
    if let Some(id) = spawn_id {
        obj.set_property(TARGET_ITEM, GDValue::Group(id));
    }
    if let Some(pos) = target_pos {
        obj.set_property(TARGET_ITEM_2, GDValue::Group(pos));
    }
    obj
}

// items and counters

/// Returns a counter object
/// # Arguments
/// * `config`: General object options, such as position and scale
/// * `item_id`: ID of the counter
/// * `timer`: Is a timer?
/// * `align`: Visual alignment of counter object. See [`ItemAlign`] struct.
/// * `seconds_only`: Show only seconds if timer?
/// * `special_mode`: Other special mode of timer. See CounterMode struct.
pub fn counter_object(
    item: Item,
    align: ItemAlign,
    seconds_only: bool,
) -> GDObject {
    let mut obj = GDObject::from_id(COUNTER);
    obj.set_property(SECONDS_ONLY, GDValue::Bool(seconds_only));
    obj.set_property(COUNTER_ALIGNMENT, GDValue::Int(align as i32));
    match item {
        Item::Attempts | Item::MainTime | Item::Points => {
            obj.set_property(SPECIAL_COUNTER_MODE, GDValue::Int(item.as_special_mode_i32()));
        }
        Item::Counter(c) => {
            obj.set_property(INPUT_ITEM_1, GDValue::Item(c));
        }
        Item::Timer(t) => {
            obj.set_property(INPUT_ITEM_1, GDValue::Item(t));
            obj.set_property(IS_TIMER, GDValue::Bool(true));
        }
    }
    obj
}

/// Returns an item edit trigger
/// # Arguments
/// * `config`: General object options, such as position and scale
/// * `operand1`: Optional first operand, tuple of (ID, item type)
/// * `operand2`: Optional second operand, tuple of (ID, item type)
/// * `target_id`: Target item id
/// * `target_type`: Target item type
/// * `modifier`: f64 modifier; default is 1.0
/// * `assign_op`: operator for modifying target; see [`Op`] enum. An `Op::Add` is equivalent to `+=`.
/// * `multiply_mod`: whether the result between operands should be multiplied or divided by the mod.
/// * `id_op`: operator between operands 1 and 2; see [`Op`] enum.
/// * `id_rounding`: rounding mode of the result after both operands are evaluated; see [`RoundMode`] enum.
/// * `result_rounding`: rounding mode of the final result; see [`RoundMode`] enum.
/// * `id_sign`: sign mode of the result after both operands are evaluated; see [`SignMode`] enum.
/// * `result_sign`: sign mode of the final result; see [`SignMode`] enum.
pub fn item_edit(
    operand1: Option<Item>,
    operand2: Option<Item>,
    target: Item,
    modifier: f64,
    assign_op: Op,
    multiply_mod: bool,
    id_op: Option<Op>,
    id_rounding: RoundMode,
    result_rounding: RoundMode,
    id_sign: SignMode,
    result_sign: SignMode,
) -> GDObject {
    let mod_op = if multiply_mod { Op::Mul } else { Op::Div };
    let id_op = id_op.unwrap_or(Op::Add);

    let mut obj = GDObject::from_id(TRIGGER_ITEM_EDIT);
    obj.set_property(TARGET_ITEM, GDValue::Item(target.id()));
    obj.set_property(TARGET_ITEM_TYPE, GDValue::Int(target.get_type_as_i32()));
    obj.set_property(MODIFIER, GDValue::Float(modifier));
    obj.set_property(LEFT_OPERATOR, GDValue::Int(assign_op as i32));
    obj.set_property(RIGHT_OPERATOR, GDValue::Int(id_op as i32));
    obj.set_property(COMPARE_OPERATOR, GDValue::Int(mod_op as i32));
    obj.set_property(LEFT_ROUND_MODE, GDValue::Int(id_rounding as i32));
    obj.set_property(RIGHT_ROUND_MODE, GDValue::Int(result_rounding as i32));
    obj.set_property(LEFT_SIGN_MODE, GDValue::Int(id_sign as i32));
    obj.set_property(RIGHT_SIGN_MODE, GDValue::Int(result_sign as i32));
    if let Some(item) = operand1 {
        obj.set_property(INPUT_ITEM_1, GDValue::Item(item.id()));
        obj.set_property(FIRST_ITEM_TYPE, GDValue::Int(item.get_type_as_i32()));
    }
    if let Some(item) = operand2 {
        obj.set_property(INPUT_ITEM_2, GDValue::Item(item.id()));
        obj.set_property(SECOND_ITEM_TYPE, GDValue::Int(item.get_type_as_i32()));
    }
    obj
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CompareOperand {
    pub operand_item: Item,
    pub modifier: f64,
    pub mod_op: Op,
    pub rounding: RoundMode,
    pub sign: SignMode,
}

impl CompareOperand {
    pub fn number_literal(num: f64) -> Self {
        Self {
            operand_item: Item::Counter(0),
            modifier: num,
            mod_op: Op::Mul,
            rounding: RoundMode::None,
            sign: SignMode::None,
        }
    }
}

impl From<Item> for CompareOperand {
    fn from(value: Item) -> Self {
        Self {
            operand_item: value,
            modifier: 1.0,
            mod_op: Op::Mul,
            rounding: RoundMode::None,
            sign: SignMode::None,
        }
    }
}

/// Returns an item compare trigger
/// # Arguments
/// * `config`: General object options, such as position and scale
/// * `true_id`: Group that is activated when the comparison is true
/// * `false_id`: Group that is activated when the comparison is false
/// * \*`lhs`: [`CompareOperand`] config struct for left-hand side operand.
/// * \*`rhs`: [`CompareOperand`] config struct for right-hand side operand.
/// The modifier is applied to each respective operand according to the specified modifier operator.
/// The round and sign modes are applied at the end of evaluation to each operand.
/// The right-hand side will be just the modifier if the item id is left as 0 (not specified).
/// This is useful when it is necessary to compare an item value and an integer or float literal.
/// * `compare_op`: Operator used to compare the two sides. See [`CompareOp`] enum.
/// * `tolerance`: Tolerant range of comparsion. Comparsion will be true if the absolute resulting value is less than or equal to the tolerance.
///
/// \*The modifier operators describe how the modifier interacts with the item, except for setting the item
pub fn item_compare(
    true_id: i16,
    false_id: i16,
    lhs: CompareOperand,
    rhs: CompareOperand,
    compare_op: CompareOp,
    tolerance: f64,
) -> GDObject {
    let mut obj = GDObject::from_id(TRIGGER_ITEM_COMPARE);
    obj.set_property(TARGET_ITEM, GDValue::Item(true_id));
    obj.set_property(TARGET_ITEM_2, GDValue::Item(false_id));
    obj.set_property(INPUT_ITEM_1, GDValue::Item(lhs.operand_item.id()));
    obj.set_property(INPUT_ITEM_2, GDValue::Item(rhs.operand_item.id()));
    obj.set_property(FIRST_ITEM_TYPE, GDValue::Int(lhs.operand_item.get_type_as_i32()));
    obj.set_property(SECOND_ITEM_TYPE, GDValue::Int(rhs.operand_item.get_type_as_i32()));
    obj.set_property(MODIFIER, GDValue::Float(lhs.modifier));
    obj.set_property(SECOND_MODIFIER, GDValue::Float(rhs.modifier));
    obj.set_property(LEFT_OPERATOR, GDValue::Int(lhs.mod_op as i32));
    obj.set_property(RIGHT_OPERATOR, GDValue::Int(rhs.mod_op as i32));
    obj.set_property(COMPARE_OPERATOR, GDValue::Int(compare_op as i32));
    obj.set_property(TOLERANCE, GDValue::Float(tolerance));
    obj.set_property(LEFT_ROUND_MODE, GDValue::Int(lhs.rounding as i32));
    obj.set_property(RIGHT_ROUND_MODE, GDValue::Int(rhs.rounding as i32));
    obj.set_property(LEFT_SIGN_MODE, GDValue::Int(lhs.rounding as i32));
    obj.set_property(RIGHT_SIGN_MODE, GDValue::Int(rhs.rounding as i32));
    obj
}

/// Returns a persistent item trigger
/// # Arguments
/// * `config`: General object options, such as position and scale
/// * `item_id`: Target item ID
/// * `timer`: Targets a timer with the corresponding ID if enabled
/// * `persistent`: make this item persistent?
/// * `target_all`: Target all persistent items?
/// * `reset`: Reset item(s) to 0?
pub fn persistent_item(
    item_id: i16,
    timer: bool,
    persistent: bool,
    target_all: bool,
    reset: bool,
) -> GDObject {
    let mut obj = GDObject::from_id(TRIGGER_PERSISTENT_ITEM);
    obj.set_property(TARGET_ITEM, GDValue::Item(item_id));
    obj.set_property(SET_PERSISTENT_ITEM, GDValue::Bool(persistent));
    obj.set_property(TARGET_ALL_PERSISTENT_ITEMS, GDValue::Bool(target_all));
    obj.set_property(RESET_ITEM_TO_0, GDValue::Bool(reset));
    obj.set_property(TIMER, GDValue::Bool(timer));
    obj
}

// spawners

/// Returns a random trigger
/// # Arguments
/// * `config`: General object options, such as position and scale
/// * `chance`: chance to trigger group 1
/// * `target_group1`: target group 1
/// * `target_group1`: target group 2
pub fn random_trigger(
    chance: f64,
    target_group1: i16,
    target_group2: i16,
) -> GDObject {
    let mut obj = GDObject::from_id(TRIGGER_RANDOM);
    obj.set_property(TARGET_ITEM, GDValue::Group(target_group1));
    obj.set_property(TARGET_ITEM_2, GDValue::Group(target_group2));
    obj.set_property(DURATION_GROUP_TRIGGER_CHANCE, GDValue::Float(chance));
    obj
}

/// Returns a spawn trigger
/// # Arguments
/// * `config`: General object options, such as position and scale
/// * `spawn_id`: Spawns this group
/// * `delay`: Delay between beign triggered and spawning the group
/// * `delay_variation`: Random variation on delay
/// * `reset_remap`: Resets the remapping of group IDs
/// * `spawn_ordered`: Spawns constituents of group in the order of x-position
/// * `preview_disable`: prevents the trigger's resulting spawns from being rendered in editor preview
pub fn spawn_trigger(
    spawn_id: i16,
    delay: f64,
    delay_variation: f64,
    reset_remap: bool,
    spawn_ordered: bool,
    preview_disable: bool,
) -> GDObject {
    let mut obj = GDObject::from_id(TRIGGER_SPAWN);
    obj.set_property(TARGET_ITEM, GDValue::Group(spawn_id));
    obj.set_property(SPAWN_DELAY, GDValue::Float(delay));
    obj.set_property(DISABLE_PREVIEW, GDValue::Bool(preview_disable));
    obj.set_property(SPAWN_ORDERED, GDValue::Bool(spawn_ordered));
    obj.set_property(SPAWN_DELAY_VARIATION, GDValue::Float(delay_variation));
    obj.set_property(RESET_REMAP, GDValue::Bool(reset_remap));
    obj
}

/// Returns an on-death trigger
/// # Arguments
/// * `config`: General object options, such as position and scale
/// * `target_group`: Spawns this group
/// * `activate_group`: Activate this group (instead of toggling off)?
#[inline(always)]
pub fn on_death(target_group: i16, activate_group: bool) -> GDObject {
    let mut obj = GDObject::from_id(TRIGGER_ON_DEATH);
    obj.set_property(TARGET_ITEM, GDValue::Group(target_group));
    obj.set_property(ACTIVATE_GROUP, GDValue::Bool(activate_group));
    obj
}

/// Returns a particle spawner trigger
/// # Arguments
/// * `config`: General object options, such as position and scale
/// * `particle_group`: Group that contains the particle objects
/// * `position_group`: Group at which the particles will be spawned
/// * `position_offsets`: (x, y) tuple for offsets from their original spawn location.
/// Note: all particle objects spawn in the same position, regardless of their offsets within their group.
/// * `position_variation`: (x, y) tuple for range of possible random positional variation.
/// * `rotation_config`: (rotation, variation) tuple that describes the rotation of the particles + random offset range
/// * `scale_config`: (scale, variation) tuple that describes the scale of the particles + random offset range
/// * `match_rotation`: makes all of the particles in the group be rotated in the same direction.
pub fn spawn_particle(
    particle_group: i16,
    position_group: i16,
    position_offsets: Option<(i32, i32)>,
    position_variation: Option<(i32, i32)>,
    rotation_config: Option<(i32, i32)>,
    scale_config: Option<(f64, f64)>,
    match_rotation: bool,
) -> GDObject {
    let mut obj = GDObject::from_id(TRIGGER_SPAWN_PARTICLE);
    obj.set_property(TARGET_ITEM, GDValue::Group(particle_group));
    obj.set_property(TARGET_ITEM_2, GDValue::Group(position_group));
    obj.set_property(MATCH_ROTATION_OF_SPAWNED_PARTICLES, GDValue::Bool(match_rotation));
    if let Some((x, y)) = position_offsets {
        obj.set_property(X_OFFSET_OF_SPAWNED_PARTICLES, GDValue::Int(x));
        obj.set_property(Y_OFFSET_OF_SPAWNED_PARTICLES, GDValue::Int(y));
    }
    if let Some((x, y)) = position_variation {
        obj.set_property(X_OFFSET_VARIATION_OF_SPAWNED_PARTICLES, GDValue::Int(x));
        obj.set_property(Y_OFFSET_VARIATION_OF_SPAWNED_PARTICLES, GDValue::Int(y));
    }
    if let Some((rot, var)) = rotation_config {
        obj.set_property(ROTATION_OF_SPAWNED_PARTICLES, GDValue::Int(rot));
        obj.set_property(ROTATION_VARIATION_OF_SPAWNED_PARTICLES, GDValue::Int(var));
    }
    if let Some((scale, var)) = scale_config {
        obj.set_property(SCALE_OF_SPAWNED_PARTICLES, GDValue::Float(scale));
        obj.set_property(SCALE_VARIATION_OF_SPAWNED_PARTICLES, GDValue::Float(var));
    }
    obj
}

// collision blocks

/// Returns a collision block object
/// # Arguments
/// * `config`: General object options, such as position and scale
/// * `id`: Collision block ID
/// * `dynamic`: Does this block register collisions with other collision blocks?
#[inline(always)]
pub fn collision_block(id: i16, dynamic: bool) -> GDObject {
    let mut obj = GDObject::from_id(COLLISION_BLOCK);
    obj.set_property(INPUT_ITEM_1, GDValue::Item(id));
    obj.set_property(DYNAMIC_BLOCK, GDValue::Bool(dynamic));
    obj
}

/// Returns a toggle block object
/// # Arguments
/// * `config`: General object options, such as position and scale
/// * `target_group`: Spawns this group
/// * `activate_group`: Activate/spawn group instead of deactivating?
/// * `claim_touch`: Disable buffer clicking?
/// * `multi_activate`: Allow multiple activations?
/// * `spawn_only`: Spawn only without toggling?
#[inline(always)]
pub fn toggle_block(
    target_group: i16,
    activate_group: bool,
    claim_touch: bool,
    multi_activate: bool,
    spawn_only: bool,
) -> GDObject {
    let mut obj = GDObject::from_id(TOGGLE_BLOCK);
    obj.set_property(TARGET_ITEM, GDValue::Group(target_group));
    obj.set_property(ACTIVATE_GROUP, GDValue::Bool(activate_group));
    obj.set_property(MULTI_ACTIVATE, GDValue::Bool(multi_activate));
    obj.set_property(CLAIM_TOUCH, GDValue::Bool(claim_touch));
    obj.set_property(SPAWN_ONLY, GDValue::Bool(spawn_only));
    obj
}

/// Returns a state block object
/// # Arguments
/// * `config`: General object options, such as position and scale
/// * `state_on`: Group that is activated when the player enters this block's hitbox
/// * `state_off`: Group that is activated when the player exits this block's hitbox
#[inline(always)]
pub fn state_block(state_on: i16, state_off: i16) -> GDObject {
    let mut obj = GDObject::from_id(COLLISION_STATE_BLOCK);
    obj.set_property(TARGET_ITEM, GDValue::Group(state_on));
    obj.set_property(TARGET_ITEM_2, GDValue::Group(state_off));
    obj
}

/// Returns a collision trigger
/// # Arguments
/// * `config`: General object options, such as position and scale
/// * `collider1`: ID of first collision block
/// * `collider2`: ID of second collision block
/// * `target_id`: ID of group that is activated when the two colliders collide
/// * `collide_player1`: whether to check for collision with player 1 instead of collider 1
/// * `collide_player2`: whether to check for collision with player 2 instead of collider 1.
/// Does not override collision checking with player 1 if `collide_player1` is also true.
/// * `collide_both_players`: whether to check for collision between the two players instead of two collision blocks
/// * `activate_group`: whether this trigger will activate or deactivate the target group
/// * `trigger_on_exit`: activates group when the two colliders' hitboxes stop overlapping after collision
/// instead of when they start colliding.
///
/// **Note**: At least one of the collider blocks must be dynamic for this collision to register.
#[inline(always)]
pub fn collision_trigger(
    collider1: i16,
    collider2: i16,
    target_id: i16,
    collide_player1: bool,
    collide_player2: bool,
    collide_both_players: bool,
    activate_group: bool,
    trigger_on_exit: bool,
) -> GDObject {
    let mut obj = GDObject::from_id(TRIGGER_COLLISION);
    obj.set_property(INPUT_ITEM_1, GDValue::Item(collider1));
    obj.set_property(INPUT_ITEM_2, GDValue::Item(collider2));
    obj.set_property(TARGET_ITEM, GDValue::Item(target_id));
    obj.set_property(CONTROLLING_PLAYER_1, GDValue::Bool(collide_player1));
    obj.set_property(CONTROLLING_PLAYER_2, GDValue::Bool(collide_player2));
    obj.set_property(CONTROLLING_TARGET_PLAYER, GDValue::Bool(collide_both_players));
    obj.set_property(ACTIVATE_GROUP, GDValue::Bool(activate_group));
    obj.set_property(TRIGGER_ON_EXIT, GDValue::Bool(trigger_on_exit));
    obj
}

/// Returns a collision trigger
///
/// Activates a group when the two colliders collide or do not collide.
/// This condition is only checked once and never again
/// # Arguments
/// * `config`: General object options, such as position and scale
/// * `collider1`: ID of first collision block
/// * `collider2`: ID of second collision block
/// * `true_id`: ID of group that is activated if the two colliders collide
/// * `false_id`: ID of group that is activated if the two colliders do not collide
/// * `collide_player1`: whether to check for collision with player 1 instead of collider 1
/// * `collide_player2`: whether to check for collision with player 2 instead of collider 1.
/// Does not override collision checking with player 1 if `collide_player1` is also true.
/// * `collide_both_players`: whether to check for collision between the two players instead of two collision blocks
#[inline(always)]
pub fn instant_coll_trigger(
    collider1: i16,
    collider2: i16,
    true_id: i16,
    false_id: i16,
    collide_player1: bool,
    collide_player2: bool,
    collide_both_players: bool,
) -> GDObject {
    let mut obj = GDObject::from_id(TRIGGER_COLLISION);
    obj.set_property(INPUT_ITEM_1, GDValue::Item(collider1));
    obj.set_property(INPUT_ITEM_2, GDValue::Item(collider2));
    obj.set_property(TARGET_ITEM, GDValue::Item(true_id));
    obj.set_property(TARGET_ITEM_2, GDValue::Item(false_id));
    obj.set_property(CONTROLLING_PLAYER_1, GDValue::Bool(collide_player1));
    obj.set_property(CONTROLLING_PLAYER_2, GDValue::Bool(collide_player2));
    obj.set_property(CONTROLLING_TARGET_PLAYER, GDValue::Bool(collide_both_players));
    obj
}

// time triggers

/// Returns a time trigger
/// # Arguments
/// * `config`: General object options, such as position and scale
/// * `start_time`: Starting time of the timer
/// * `stop_time`: Target time that is set to be reached.
/// * `pause_when_reached`: Whether to pause the timer when the target time is reached
/// * `time_mod`: Time value multiplier
/// * `timer_id`: Target timer
/// * `target_group`: Group that is activated when the timer reaches the target value
/// * `ignore_timewarp`: Ignore timewarp when running the timer
/// * `start_paused`: Pause timer immediately after starting
/// * `dont_override`: Only starts the timer if any of these are met:
/// 	1. Target timer is at 0.00
/// 	2. The `start_paused` option is on
/// 	3. The timer is not currently counting
pub fn time_trigger(
    start_time: f64,
    stop_time: f64,
    pause_when_reached: bool,
    time_mod: f64,
    timer_id: i16,
    target_group: i16,
    ignore_timewarp: bool,
    start_paused: bool,
    dont_override: bool,
) -> GDObject {
    let mut obj = GDObject::from_id(TRIGGER_TIME);
    obj.set_property(START_TIME, GDValue::Float(start_time));
    obj.set_property(TARGET_TIME, GDValue::Float(stop_time));
    obj.set_property(PAUSE_AT_TARGET_TIME, GDValue::Bool(pause_when_reached));
    obj.set_property(TIME_VALUE_MULTIPLER, GDValue::Float(time_mod));
    obj.set_property(INPUT_ITEM_1, GDValue::Item(timer_id));
    obj.set_property(TARGET_ITEM, GDValue::Group(target_group));
    obj.set_property(IGNORE_TIMEWARP, GDValue::Bool(ignore_timewarp));
    obj.set_property(START_PAUSED_TIMER, GDValue::Bool(start_paused));
    obj.set_property(DONT_OVERRIDE, GDValue::Bool(dont_override));
    obj
}

/// Returns a time control trigger
/// # Arguments
/// * `config`: General object options, such as position and scale
/// * `id`: Timer ID
/// * `stop`: If enabled, stops the timer; otherwise, starts the timer.
#[inline(always)]
pub fn time_control(id: i16, stop: bool) -> GDObject {
    let mut obj = GDObject::from_id(TRIGGER_TIME_CONTROL);
    obj.set_property(INPUT_ITEM_1, GDValue::Item(id));
    obj.set_property(STOP_TIME_COUNTER, GDValue::Bool(stop));
    obj
}

/// Returns a time event trigger
/// # Arguments
/// * `config`: General object options, such as position and scale
/// * `id`: Timer ID
/// * `target_group`: If enabled, stops the timer; otherwise, starts the timer.
/// * `target_time`: At what time the timer should be to activate objects in `target_group`.
/// * `multi_activate`: Should this event be triggerable multiple times?
#[inline(always)]
pub fn time_event(
    id: i16,
    target_group: i16,
    target_time: f64,
    multi_activate: bool,
) -> GDObject {
    let mut obj = GDObject::from_id(TRIGGER_TIME_EVENT);
    obj.set_property(INPUT_ITEM_1, GDValue::Group(id));
    obj.set_property(TARGET_ITEM, GDValue::Group(target_group));
    obj.set_property(TARGET_TIME, GDValue::Float(target_time));
    obj.set_property(MULTIACTIVATABLE_TIME_EVENT, GDValue::Bool(multi_activate));
    obj
}

// camera triggers

/// Returns a camera zoom trigger
/// # Arguments
/// * `config`: General object options, such as position and scale
/// * `zoom`: Resulting camera zoom. Default is 1.0
/// * `time`: Time to zoom
/// * `easing`: Zoom easing config. See [`MoveEasing`] struct.
pub fn camera_zoom(
    zoom: f64,
    time: f64,
    easing: Option<(MoveEasing, f64)>,
) -> GDObject {
    let mut obj = GDObject::from_id(TRIGGER_CAMERA_ZOOM);
    obj.set_property(DURATION_GROUP_TRIGGER_CHANCE, GDValue::Float(time));
    obj.set_property(CAMERA_ZOOM, GDValue::Float(zoom));
    add_easing_obj(&mut obj, easing);
    obj
}

/// Returns a camera guide object
/// # Arguments
/// * `config`: General object options, such as position and scale
/// * `zoom`: Zoom of camera guide
/// * `offset_x`: Center offset from this object in x axis
/// * `offset_y`: Center offset from this object in y axis
/// * `opacity`: Opacity of guidelines
#[inline(always)]
pub fn camera_guide(
    zoom: f64,
    offset_x: i32,
    offset_y: i32,
    opacity: f64,
) -> GDObject {
    let mut obj = GDObject::from_id(CAMERA_GUIDE);
    obj.set_property(MOVE_UNITS_X, GDValue::Int(offset_x));
    obj.set_property(MOVE_UNITS_Y, GDValue::Int(offset_y));
    obj.set_property(CAMERA_ZOOM, GDValue::Float(zoom));
    obj.set_property(CAMERA_GUIDE_PREVIEW_OPACITY, GDValue::Float(opacity));
    obj
}

// im too lazy to organise ts

/// Returns a follow trigger object
/// # Arguments
/// * `config`: General object options, such as position and scale
/// * `x_mod`: Multiplier for x-axis movement of follow group
/// * `y_mod`: Multiplier for y-axis movement of follow group
/// * `follow_time`: Time that the follow group is followed for. -1.0 = infinite.
/// * `target_group`: Group that is following
/// * `follow_group`: Group that is being followed
#[inline(always)]
pub fn follow_trigger(
    x_mod: f64,
    y_mod: f64,
    follow_time: f64,
    target_group: i16,
    follow_group: i16,
) -> GDObject {
    let mut obj = GDObject::from_id(TRIGGER_FOLLOW);
    obj.set_property(DURATION_GROUP_TRIGGER_CHANCE, GDValue::Float(follow_time));
    obj.set_property(XAXIS_FOLLOW_MOD, GDValue::Float(x_mod));
    obj.set_property(YAXIS_FOLLOW_MOD, GDValue::Float(y_mod));
    obj.set_property(TARGET_ITEM, GDValue::Group(target_group));
    obj.set_property(TARGET_ITEM_2, GDValue::Group(follow_group));
    obj
}

/// Returns an animate trigger object
/// # Arguments
/// * `config`: General object options, such as position and scale
/// * `target_group`: Objects to animate
/// * `animation`: Animation ID, provided in [`Anim`] enum
#[inline(always)]
pub fn animate_trigger(target_group: i16, animation: Anim) -> GDObject {
    let mut obj = GDObject::from_id(TRIGGER_ANIMATE);
    obj.set_property(TARGET_ITEM, GDValue::Group(target_group));
    obj.set_property(ANIMATION_ID, GDValue::Int(animation.as_i32()));
    obj
}

/// Returns a count trigger object
/// # Arguments
/// * `target_item`: The item/counter to watch
/// * `target_group`: Target group to activate when the count is reached
/// * `target_count`: Target count value that triggers activation
/// * `activate_group`: Whether to activate or deactivate the target group
/// * `multi_activate`: Whether or not this trigger is multi-activatable
#[inline(always)]
pub fn count_trigger(
    target_item: Item,
    target_group: i16,
    target_count: i32,
    activate_group: bool,
    multi_activate: bool,
) -> GDObject {
    let mut obj = GDObject::from_id(TRIGGER_COUNT);
    obj.set_property(INPUT_ITEM_1, GDValue::Item(target_item.id()));
    obj.set_property(TARGET_ITEM_TYPE, GDValue::Int(target_item.get_type_as_i32()));
    obj.set_property(TARGET_ITEM, GDValue::Group(target_group));
    obj.set_property(TARGET_COUNT, GDValue::Int(target_count));
    obj.set_property(ACTIVATE_GROUP, GDValue::Bool(activate_group));
    obj.set_property(MULTI_ACTIVATE, GDValue::Bool(multi_activate));
    obj
}

/// Returns an advanced random trigger
/// # Arguments
/// * `config`: General object options, such as position and scale
/// * `probabilities`: List of tuples: (target group, chance to trigger this group).
/// Chances are considered relative to each other, meaning that they are not
/// precentage-based. Two groups with the same relative chance will have the same
/// (50-50) chance to be triggered
#[inline(always)]
pub fn advanced_random_trigger(probabilities: Vec<(i16, i32)>) -> GDObject {
    let mut obj = GDObject::from_id(TRIGGER_ADVANCED_RANDOM);
    obj.set_property(RANDOM_PROBABLITIES_LIST, GDValue::from_prob_list(probabilities));
    obj
}

/// Returns a UI config trigger
/// # Arguments
/// * `config`: General object options, such as position and scale
/// * `target_group`: the UI objects
/// * `ui_reference_obj`: Group with a single object that is a reference for the center of the camera.
/// * `x_reference`: Reference position for the element on the X-axis
/// * `y_reference`: Reference position for the element on the Y-axis
/// * `x_ref_relative`: Whether or not the x-axis position scales with aspect ratio
/// * `y_ref_relative`: Whether or not the y-axis position scales with aspect ratio
#[inline(always)]
pub fn ui_config_trigger(
    target_group: i16,
    ui_reference_obj: i16,
    x_reference: UIReferencePos,
    y_reference: UIReferencePos,
    x_ref_relative: bool,
    y_ref_relative: bool,
) -> GDObject {
    let mut obj = GDObject::from_id(UI_CONFIG);
    obj.set_property(TARGET_ITEM, GDValue::Group(target_group));
    obj.set_property(TARGET_ITEM_2, GDValue::Group(ui_reference_obj));
    obj.set_property(X_REFERENCE_POSITION, GDValue::Int(x_reference as i32));
    obj.set_property(Y_REFERENCE_POSITION, GDValue::Int(y_reference as i32 + 4));
    obj.set_property(X_REFERENCE_IS_RELATIVE, GDValue::Bool(x_ref_relative));
    obj.set_property(Y_REFERENCE_IS_RELATIVE, GDValue::Bool(y_ref_relative));
    obj
}

/// Returns a rotate trigger
/// # Arguments
/// * `config`: General object options, such as position and scale
/// * `move_time`: Time to rotate the target
/// * `rotation_mode`: See [`RotationMode`]
/// * `dynamic_mode`: Update location of aim group in real time]
/// * `lock_object_rotation`: Prevent target object from rotating around its center
/// * `easing`: optional move easing and rate. See [`MoveEasing`]
/// * `target_group`: Group that will rotate
/// * `center_group_id`: Group that is being rotated around
/// * `bounding_box`: Optional vertices of a bounding box that limit the position of the rotation group.
/// The tuple corresponds to the `MinX`, `MinY`, `MaxX`, `MaxY` group ids respectively in the rotate trigger.
pub fn rotate_trigger(
    move_time: f64,
    rotation_mode: RotationMode,
    dynamic_mode: bool,
    lock_object_rotation: bool,
    easing: Option<(MoveEasing, f64)>,
    target_group: i16,
    center_group_id: i16,
    bounding_box: Option<(i16, i16, i16, i16)>,
) -> GDObject {
    let mut obj = GDObject::from_id(TRIGGER_ROTATION);
    obj.set_property(DURATION_GROUP_TRIGGER_CHANCE, GDValue::Float(move_time));
    obj.set_property(DYNAMIC_MOVE, GDValue::Bool(dynamic_mode));
    obj.set_property(LOCK_OBJECT_ROTATION, GDValue::Bool(lock_object_rotation));
    obj.set_property(TARGET_ITEM, GDValue::Group(target_group));
    obj.set_property(TARGET_ITEM_2, GDValue::Group(center_group_id));

    match rotation_mode {
        RotationMode::Aim(cfg) => {
            obj.set_property(TARGET_MOVE_MODE, GDValue::Bool(true));
            obj.set_property(ROTATION_TARGET_ID, GDValue::Group(cfg.aim_target));
            obj.set_property(ROTATION_OFFSET, GDValue::Float(cfg.rot_offset));
            if let Some(player) = cfg.player_target {
                obj.set_property(match player {
                    RotationPlayerTarget::Player1 => CONTROLLING_PLAYER_1,
                    RotationPlayerTarget::Player2 => CONTROLLING_PLAYER_2,
                }, GDValue::Bool(true));
            }
        }
        RotationMode::Follow(cfg) => {
            obj.set_property(DIRECTIONAL_MOVE_MODE, GDValue::Bool(true));
            obj.set_property(ROTATION_TARGET_ID, GDValue::Group(cfg.aim_target));
            obj.set_property(ROTATION_OFFSET, GDValue::Float(cfg.rot_offset));
            if let Some(player) = cfg.player_target {
                obj.set_property(match player {
                    RotationPlayerTarget::Player1 => CONTROLLING_PLAYER_1,
                    RotationPlayerTarget::Player2 => CONTROLLING_PLAYER_2,
                }, GDValue::Bool(true));
            }
        }
        RotationMode::Default(cfg) => {
            obj.set_property(ROTATE_DEGREES, GDValue::Float(cfg.degrees));
            obj.set_property(ROTATE_X360, GDValue::Int(cfg.x360));
        }
    }

    add_easing_obj(&mut obj, easing);
    if let Some((min_x, min_y, max_x, max_y)) = bounding_box {
        obj.set_property(MINX_ID, GDValue::Group(min_x));
        obj.set_property(MINY_ID, GDValue::Group(min_y));
        obj.set_property(MAXX_ID, GDValue::Group(max_x));
        obj.set_property(MAXY_ID, GDValue::Group(max_y));
    }

    obj
}

/// Returns a scale trigger
/// # Arguments
/// * `config`: General object options, such as position and scale
/// * `x_scale`: Scale of target on x-axis
/// * `y_scale`: Scale of target on y-axis
/// * `div_by_value_x`: Divides the x scale by the existing x-axis scale value of the target
/// * `div_by_value_y`: Divides the y scale by the existing y-axis scale value of the target
/// * `easing`: Optional move easing and rate. See [`MoveEasing`]
/// * `center_group_id`: Center of group that is being scaled. Leave as 0 to use the default center
/// * `target_group`: Group that is being scaled.
/// * `duration`: How long the scaling will be
/// * `only_move`: Makes the objects only move as if they were scaled, but not actually scale them
/// * `relative_scale`: Bases scaling on the center object
/// * `relative_rotation`: Rotates the x and y axes too
pub fn scale_trigger(
    x_scale: f64,
    y_scale: f64,
    div_by_value_x: bool,
    div_by_value_y: bool,
    easing: Option<(MoveEasing, f64)>,
    center_group_id: i16,
    target_group: i16,
    duration: f64,
    only_move: bool,
    relative_scale: bool,
    relative_rotation: bool,
) -> GDObject {
    let mut obj = GDObject::from_id(TRIGGER_SCALE);
    obj.set_property(NEW_X_SCALE, GDValue::Float(x_scale));
    obj.set_property(NEW_Y_SCALE, GDValue::Float(y_scale));
    obj.set_property(DIV_BY_VALUE_X, GDValue::Bool(div_by_value_x));
    obj.set_property(DIV_BY_VALUE_Y, GDValue::Bool(div_by_value_y));
    obj.set_property(TARGET_ITEM, GDValue::Group(target_group));
    obj.set_property(TARGET_ITEM_2, GDValue::Group(center_group_id));
    obj.set_property(DURATION_GROUP_TRIGGER_CHANCE, GDValue::Float(duration));
    obj.set_property(ONLY_MOVE, GDValue::Bool(only_move));
    obj.set_property(RELATIVE_SCALE, GDValue::Bool(relative_scale));
    obj.set_property(RELATIVE_ROTATION, GDValue::Bool(relative_rotation));
    add_easing_obj(&mut obj, easing);
    obj
}

/// Returns a scale trigger
/// # Arguments
/// * `config`: General object options, such as position and scale
/// * `speed`: Follow speed in the range [0.0, 1.0]; 1.0 = instantaneously snaps to player y-pos
/// * `delay`: Delay of the following group
/// * `offset`: Y offset of the following group
/// * `max_speed`: Speed limit of the following group
/// * `move_time`: How long the group will follow the player
/// * `target_group`: The group that is following the player's y-pos
#[inline(always)]
pub fn follow_player_y(
    speed: f64,
    delay: f64,
    offset: i32,
    max_speed: f64,
    move_time: f64,
    target_group: i16,
) -> GDObject {
    let mut obj = GDObject::from_id(TRIGGER_FOLLOW_PLAYER_Y);
    obj.set_property(TARGET_ITEM, GDValue::Group(target_group));
    obj.set_property(FOLLOW_SPEED, GDValue::Float(speed));
    obj.set_property(FOLLOW_DELAY, GDValue::Float(delay));
    obj.set_property(FOLLOW_OFFSET, GDValue::Int(offset));
    obj.set_property(MAX_FOLLOW_SPEED, GDValue::Float(max_speed));
    obj.set_property(DURATION_GROUP_TRIGGER_CHANCE, GDValue::Float(move_time));
    obj
}

/// Returns a middleground config trigger
/// # Arguments
/// * `config`: General object options, such as position and scale
#[inline(always)]
pub fn mg_config(
    offset_y: i32,
    easing: Option<(MoveEasing, f64)>,
) -> GDObject {
    let mut obj = GDObject::from_id(TRIGGER_MIDDLEGROUND_CONFIG);
    obj.set_property(MOVE_UNITS_Y, GDValue::Int(offset_y));
    add_easing_obj(&mut obj, easing);
    obj
}

fn add_easing_obj(obj: &mut GDObject, easing: Option<(MoveEasing, f64)>) {
    if let Some((easing, rate)) = easing {
        obj.set_property(MOVE_EASING, GDValue::Easing(easing));
        obj.set_property(EASING_RATE, GDValue::Float(rate));
    }
}

/// Returns an event config trigger
/// # Arguments
/// * `config`: General object options, such as position and scale
pub fn event_trigger(
    target_group: i16,
    events: Vec<Event>,
    extra_id: i16,
    extra_id2: ExtraID2,
) -> GDObject {
    let mut obj = GDObject::from_id(TRIGGER_EVENT);
    obj.set_property(IS_INTERACTABLE, GDValue::Bool(true));
    obj.set_property(TARGET_ITEM, GDValue::Group(target_group));
    obj.set_property(EVENT_LISTENERS, GDValue::Events(events));
    obj.set_property(EVENT_EXTRA_ID, GDValue::Group(extra_id));
    obj.set_property(EVENT_EXTRA_ID_2, GDValue::Int(extra_id2 as i32));
    obj
}

/* TODO: trigger constructors
 * Animation triggers
 * advanced follow
 * edit advanced follow
 * re-target advanced follow
 * keyframe setup trigger
 * keyframe setup object
 *
 * Area triggers
 * area move
 * area rotate
 * area scale
 * area fade
 * area tint
 * edit area move
 * edit area rotate
 * edit area scale
 * edit area fade
 * edit area tint
 * enter area move
 * enter area rotate
 * enter area scale
 * enter area fade
 * enter area tint
 * enter area stop
 * area stop
 *
 * Background triggers
 * switch bg
 * sdwitch ground
 * switch mg
 *
 * Item triggers
 * touch trigger
 * instant count trigger
 * pickup trigger
 *
 * Spawner triggers
 * sequence
 *
 * Camera
 * static camera
 * offset camera
 * gameplay offset camera
 * rotate camera
 * edge camera
 * camera mode
 *
 * Gameplay triggers
 * rotate gameplay
 *
 * Sound triggers
 * song trigger
 * edit song trigger
 * sfx trigger
 * edit sfx trigger
 *
 * Time triggers
 * time trigger
 *
 * Misc.
 * bpm marker
 * gradient
 *
 * Player triggers
 * options
 * teleport trigger
 *
 * Shaders
 * shader setup
 * shock wave shader
 * shock line shader
 * glitch shader
 * chromatic shader
 * chromatic glitch shader
 * pixelate shader
 * lens circle shader
 * radial bulb shader
 * motion blur shader
 * bulge shader
 * pinch shader
 * gray scale shader
 * sepia shader
 * invert colour shader
 * hue shader
 * edit colour shader
 * split screen shader
 */
