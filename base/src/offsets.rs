pub static CLIENT_VERSION: &str = "version-bd08027bb04e4045";

pub mod animation_track {
    pub const ANIMATION: u64 = 0xd0;
    pub const ANIMATOR: u64 = 0x118;
    pub const IS_PLAYING: u64 = 0x5a8;
    pub const LOOPED: u64 = 0xf5;
    pub const SPEED: u64 = 0xe4;
}

pub mod atmosphere {
    pub const COLOR: u64 = 0xd0;
    pub const DENSITY: u64 = 0xe8;
    pub const GLARE: u64 = 0xec;
    pub const HAZE: u64 = 0xf0;
    pub const OFFSET: u64 = 0xf4;
}

pub mod base_part {
    pub const ASSEMBLY_ANGULAR_VELOCITY: u64 = 0xfc;
    pub const ASSEMBLY_LINEAR_VELOCITY: u64 = 0xf0;
    pub const COLOR3: u64 = 0x194;
    pub const MATERIAL: u64 = 0x246;
    pub const POSITION: u64 = 0xe4;
    pub const PRIMITIVE: u64 = 0x148;
    pub const PRIMITIVE_FLAGS: u64 = 0x1ae;
    pub const PRIMITIVE_OWNER: u64 = 0x210;
    pub const ROTATION: u64 = 0xc0;
    pub const SHAPE: u64 = 0x1b1;
    pub const SIZE: u64 = 0x1b0;
    pub const TRANSPARENCY: u64 = 0xf0;
    pub const VALIDATE_PRIMITIVE: u64 = 0x6;
}

pub mod bloom_effect {
    pub const ENABLED: u64 = 0xc8;
    pub const INTENSITY: u64 = 0xd0;
    pub const SIZE: u64 = 0xd4;
    pub const THRESHOLD: u64 = 0xd8;
}

pub mod byte_code {
    pub const POINTER: u64 = 0x10;
    pub const SIZE: u64 = 0x20;
}

pub mod camera {
    pub const CAMERA_SUBJECT: u64 = 0xe8;
    pub const CAMERA_TYPE: u64 = 0x158;
    pub const FIELD_OF_VIEW: u64 = 0x160;
    pub const POSITION: u64 = 0x11c;
    pub const ROTATION: u64 = 0xf8;
    pub const VIEWPORT: u64 = 0x2e8;
}

pub mod click_detector {
    pub const MAX_ACTIVATION_DISTANCE: u64 = 0x100;
    pub const MOUSE_ICON: u64 = 0xe0;
}

pub mod data_model {
    pub const CREATOR_ID: u64 = 0x188;
    pub const GAME_ID: u64 = 0x190;
    pub const GAME_LOADED: u64 = 0x630;
    pub const JOB_ID: u64 = 0x138;
    pub const PLACE_ID: u64 = 0x198;
    pub const PLACE_VERSION: u64 = 0x1b4;
    pub const PRIMITIVE_COUNT: u64 = 0x438;
    pub const SCRIPT_CONTEXT: u64 = 0x3f0;
    pub const SERVER_IP: u64 = 0x5e0;
    pub const WORKSPACE: u64 = 0x178;
}

pub mod depth_of_field_effect {
    pub const ENABLED: u64 = 0xc8;
    pub const FAR_INTENSITY: u64 = 0xd0;
    pub const FOCUS_DISTANCE: u64 = 0xd4;
    pub const IN_FOCUS_RADIUS: u64 = 0xd8;
    pub const NEAR_INTENSITY: u64 = 0xdc;
}

pub mod f_flag {
    pub const F_LOG_SET_GET: u64 = 0x30;
    pub const VALUE: u64 = 0xc0;
}

pub mod fflags {
    pub const DEBUG_DISABLE_TIMEOUT_DISCONNECT: u64 = 0x6898e08;
    pub const ENABLE_LOAD_MODULE: u64 = 0x688de60;
    pub const PARTY_PLAYER_INACTIVITY_TIMEOUT_IN_SECONDS: u64 = 0x684892c;
    pub const PHYSICS_SENDER_MAX_BANDWIDTH_BPS: u64 = 0x6848e04;
    pub const PHYSICS_SENDER_MAX_BANDWIDTH_BPS_SCALING: u64 = 0x6848e04;
    pub const TASK_SCHEDULER_LIMIT_TARGET_FPS_TO_2402: u64 = 0x0;
    pub const TASK_SCHEDULER_TARGET_FPS: u64 = 0x75a7c64;
    pub const WEB_SOCKET_SERVICE_ENABLE_CLIENT_CREATION: u64 = 0x68a5bf8;
    pub const WORLD_STEP_MAX: u64 = 0x684ca74;
    pub const WORLD_STEPS_OFFSET_ADJUST_RATE: u64 = 0x684ca70;
}

pub mod fake_data_model {
    pub const POINTER: u64 = 0x7D909F8;
    pub const REAL_DATA_MODEL: u64 = 0x1c0;
}

pub mod gui_object {
    pub const BACKGROUND_COLOR3: u64 = 0x548;
    pub const BORDER_COLOR3: u64 = 0x554;
    pub const IMAGE: u64 = 0xa00;
    pub const LAYOUT_ORDER: u64 = 0x584;
    pub const POSITION: u64 = 0x518;
    pub const RICH_TEXT: u64 = 0xaa8;
    pub const ROTATION: u64 = 0x188;
    pub const SCREEN_GUI_ENABLED: u64 = 0x50D;
    pub const SIZE: u64 = 0x538;
    pub const TEXT: u64 = 0xe08;
    pub const TEXT_COLOR3: u64 = 0xeb8;
    pub const VISIBLE: u64 = 0x5b1;
}

pub mod humanoid {
    pub const AUTO_ROTATE: u64 = 0x1d9;
    pub const FLOOR_MATERIAL: u64 = 0x190;
    pub const HEALTH: u64 = 0x194;
    pub const HIP_HEIGHT: u64 = 0x1a0;
    pub const HUMANOID_STATE: u64 = 0x8d8;
    pub const HUMANOID_STATE_ID: u64 = 0x20;
    pub const JUMP: u64 = 0x1dd;
    pub const JUMP_HEIGHT: u64 = 0x1ac;
    pub const JUMP_POWER: u64 = 0x1b0;
    pub const MAX_HEALTH: u64 = 0x1b4;
    pub const MAX_SLOPE_ANGLE: u64 = 0x1b8;
    pub const MOVE_DIRECTION: u64 = 0x158;
    pub const RIG_TYPE: u64 = 0x1c8;
    pub const WALKSPEED: u64 = 0x1d4;
    pub const WALKSPEED_CHECK: u64 = 0x3c0;
}

pub mod instance {
    pub const ATTRIBUTE_CONTAINER: u64 = 0x48;
    pub const ATTRIBUTE_LIST: u64 = 0x18;
    pub const ATTRIBUTE_TO_NEXT: u64 = 0x58;
    pub const ATTRIBUTE_TO_VALUE: u64 = 0x18;
    pub const CHILDREN_END: u64 = 0x8;
    pub const CHILDREN_START: u64 = 0x70;
    pub const CLASS_BASE: u64 = 0xcf0;
    pub const CLASS_DESCRIPTOR: u64 = 0x18;
    pub const CLASS_NAME: u64 = 0x8;
    pub const NAME: u64 = 0xb0;
    pub const PARENT: u64 = 0x68;
}

pub mod lighting {
    pub const AMBIENT: u64 = 0xd8;
    pub const BRIGHTNESS: u64 = 0x120;
    pub const CLOCK_TIME: u64 = 0x1b8;
    pub const COLOR_SHIFT_BOTTOM: u64 = 0xf0;
    pub const COLOR_SHIFT_TOP: u64 = 0xe4;
    pub const EXPOSURE_COMPENSATION: u64 = 0x12c;
    pub const FOG_COLOR: u64 = 0xfc;
    pub const FOG_END: u64 = 0x134;
    pub const FOG_START: u64 = 0x138;
    pub const GEOGRAPHIC_LATITUDE: u64 = 0x190;
    pub const OUTDOOR_AMBIENT: u64 = 0x108;
}

pub mod local_script {
    pub const BYTE_CODE: u64 = 0x1a8;
}

pub mod mesh_part {
    pub const MESH_ID: u64 = 0x2e8;
    pub const TEXTURE: u64 = 0x318;
}

pub mod misc {
    pub const ADORNEE: u64 = 0xd0;
    pub const ANIMATION_ID: u64 = 0xd0;
    pub const REQUIRE_LOCK: u64 = 0x0;
    pub const STRING_LENGTH: u64 = 0x10;
    pub const VALUE: u64 = 0xd0;
}

pub mod model {
    pub const PRIMARY_PART: u64 = 0x278;
    pub const SCALE: u64 = 0x164;
}

pub mod module_script {
    pub const BYTE_CODE: u64 = 0x150;
}

pub mod mouse_service {
    pub const INPUT_OBJECT: u64 = 0x100;
    pub const MOUSE_POSITION: u64 = 0xec;
    pub const SENSITIVITY_POINTER: u64 = 0x7E18770;
}

pub mod player {
    pub const CAMERA_MODE: u64 = 0x318;
    pub const COUNTRY: u64 = 0x110;
    pub const DISPLAY_NAME: u64 = 0x130;
    pub const GENDER: u64 = 0xeb8;
    pub const LOCAL_PLAYER: u64 = 0x130;
    pub const MAX_ZOOM_DISTANCE: u64 = 0x310;
    pub const MIN_ZOOM_DISTANCE: u64 = 0x314;
    pub const MODEL_INSTANCE: u64 = 0x380;
    pub const MOUSE: u64 = 0xd28;
    pub const TEAM: u64 = 0x290;
    pub const USER_ID: u64 = 0x2c8;
}

pub mod player_configurer {
    pub const OVERRIDE_DURATION: u64 = 0x1F8;
    pub const POINTER: u64 = 0x7D6E030;
}

pub mod player_mouse {
    pub const ICON: u64 = 0xe0;
    pub const WORKSPACE: u64 = 0x168;
}

pub mod primitive_flags {
    pub const ANCHORED: u64 = 0x2;
    pub const CAN_COLLIDE: u64 = 0x8;
    pub const CAN_TOUCH: u64 = 0x10;
}

pub mod proximity_prompt {
    pub const ACTION_TEXT: u64 = 0xd0;
    pub const ENABLED: u64 = 0x156;
    pub const GAMEPAD_KEY_CODE: u64 = 0x13c;
    pub const HOLD_DURATION: u64 = 0x140;
    pub const KEY_CODE: u64 = 0x144;
    pub const MAX_ACTIVATION_DISTANCE: u64 = 0x148;
    pub const OBJECT_TEXT: u64 = 0xf0;
    pub const REQUIRES_LINE_OF_SIGHT: u64 = 0x157;
}

pub mod render_view {
    pub const DEVICE_D3D11: u64 = 0x8;
    pub const LIGHTING_VALID: u64 = 0x148;
    pub const VISUAL_ENGINE: u64 = 0x10;
}

pub mod run_service {
    pub const HEARTBEAT_FPS: u64 = 0xc0;
    pub const HEARTBEAT_TASK: u64 = 0xe8;
}

pub mod sky {
    pub const MOON_ANGULAR_SIZE: u64 = 0x25c;
    pub const MOON_TEXTURE_ID: u64 = 0xe0;
    pub const SKYBOX_BK: u64 = 0x110;
    pub const SKYBOX_DN: u64 = 0x140;
    pub const SKYBOX_FT: u64 = 0x170;
    pub const SKYBOX_LF: u64 = 0x1a0;
    pub const SKYBOX_ORIENTATION: u64 = 0x250;
    pub const SKYBOX_RT: u64 = 0x1d0;
    pub const SKYBOX_UP: u64 = 0x200;
    pub const STAR_COUNT: u64 = 0x260;
    pub const SUN_ANGULAR_SIZE: u64 = 0x254;
    pub const SUN_TEXTURE_ID: u64 = 0x230;
}

pub mod special_mesh {
    pub const MESH_ID: u64 = 0x108;
    pub const SCALE: u64 = 0x164;
}

pub mod stats_item {
    pub const VALUE: u64 = 0x1c8;
}

pub mod sun_rays_effect {
    pub const ENABLED: u64 = 0xd0;
    pub const INTENSITY: u64 = 0xd0;
    pub const SPREAD: u64 = 0xd4;
}

pub mod task_scheduler {
    pub const FAKE_DATA_MODEL_TO_DATA_MODEL: u64 = 0x1b0;
    pub const JOB_END: u64 = 0x1d8;
    pub const JOB_NAME: u64 = 0x18;
    pub const JOB_START: u64 = 0x1d0;
    pub const MAX_FPS: u64 = 0x1b0;
    pub const POINTER: u64 = 0x7E4ED08;
    pub const RENDER_JOB_TO_FAKE_DATA_MODEL: u64 = 0x38;
    pub const RENDER_JOB_TO_RENDER_VIEW: u64 = 0x218;
}

pub mod team {
    pub const BRICK_COLOR: u64 = 0xd0;
}

pub mod terrain {
    pub const GRASS_LENGTH: u64 = 0x1f8;
    pub const WATER_COLOR: u64 = 0x1e8;
    pub const WATER_REFLECTANCE: u64 = 0x200;
    pub const WATER_TRANSPARENCY: u64 = 0x1ec;
    pub const WATER_WAVE_SIZE: u64 = 0x208;
    pub const WATER_WAVE_SPEED: u64 = 0x20c;
}

pub mod textures {
    pub const DECAL_TEXTURE: u64 = 0x198;
    pub const TEXTURE_TEXTURE: u64 = 0x198;
}

pub mod visual_engine {
    pub const DIMENSIONS: u64 = 0x720;
    pub const POINTER: u64 = 0x79449E0;
    pub const TO_DATA_MODEL1: u64 = 0x700;
    pub const TO_DATA_MODEL2: u64 = 0x1c0;
    pub const VIEW_MATRIX: u64 = 0x120;
}

pub mod workspace {
    pub const CURRENT_CAMERA: u64 = 0x4A0;
    pub const DISTRIBUTED_GAME_TIME: u64 = 0x480;
    pub const GRAVITY: u64 = 0x1d0;
    pub const GRAVITY_CONTAINER: u64 = 0x3d8;
    pub const PRIMITIVES_POINTER1: u64 = 0x3d8;
    pub const PRIMITIVES_POINTER2: u64 = 0x240;
    pub const READ_ONLY_GRAVITY: u64 = 0xA28;
}