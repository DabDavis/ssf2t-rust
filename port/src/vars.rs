//! Where the game keeps things. Names match tools/names.tsv.

/// The start of the game's variables: what the original keeps in a5.
pub const G: u32 = 0xff_8000;
/// 16 task slots of 20 hex bytes. Byte 0: state (1 waiting, 4 ready), byte 1: frames to wait.
pub const TASKS: u32 = 0xff_0000;

pub const FRAME: u32 = G + 0x1d;
/// Inputs, active high: kicks and stick+punches of player 1, the same of 2, each followed by the last ones.
pub const P1_INPUT: u32 = G + 0x86;
pub const P1_INPUT_LAST: u32 = G + 0x88;
pub const P2_INPUT: u32 = G + 0x8a;
pub const P2_INPUT_LAST: u32 = G + 0x8c;
/// How many more tiles may go into this frame's objects.
pub const TILES_LEFT: u32 = G + 0x2bc;
pub const OBJ_COUNTS: u32 = G + 0x2be;
/// The x bits (layer priority) for objects that have none of their own.
pub const OBJ_PRIORITY: u32 = G + 0x2c2;
pub const OBJ_BANK: u32 = G + 0x2c4;
pub const OBJ_CLEAR: u32 = G + 0x2c6;
pub const HUD_DIRTY: u32 = G + 0x2c7;
pub const OBJ_BANK_READY: u32 = G + 0x2c8;
pub const LINE_SCROLL: u32 = G + 0x2ca;
pub const RND: u32 = G + 0x2d0;
/// No player: attract mode.
pub const DEMO: u32 = G + 0x2e6;
pub const DEBUG: u32 = G + 0x2e3;
/// Bits 0, 1: coin counters; 2, 3: coin locks.
pub const COIN_OUT: u32 = G + 0x2e7;
/// Set when the objects of the last frame are to be drawn again.
pub const REDRAW: u32 = G + 0x2ed;
/// The fighter in front: 0 player 1.
pub const FRONT: u32 = G + 0x2f5;
pub const EEPROM_PINS: u32 = G + 0x34c;
/// Set when the object list is begun, cleared by the input interrupt: still set at its end, it was done in time.
pub const DRAW_IN_TIME: u32 = G + 0x364;
/// The object list is being written.
pub const DRAWING: u32 = G + 0x38c;
pub const OBJ_BANK_OUT: u32 = G + 0x3a4;

/// The fighters.
pub const P1: u32 = G + 0x44e;
pub const P2: u32 = G + 0x84e;
/// How many calls of the input task go by before it skips one: the game speed.
pub const SPEED: u32 = G + 0xcd3;
pub const SCREEN_SHAKE: u32 = G + 0xddc;
/// The three layers' cameras are objects too.
pub const CAMERA1: u32 = G + 0xe4e;
pub const CAMERA2: u32 = G + 0xece;
pub const CAMERA3: u32 = G + 0xf4e;

/// The stage, 0-F.
pub const STAGE: u32 = G + 0xc4e;
/// Where camera 2 may go: left, right, bottom, top.
pub const CAMERA_LEFT: u32 = G + 0xc54;
pub const CAMERA_RIGHT: u32 = G + 0xc56;
pub const CAMERA_BOTTOM: u32 = G + 0xc58;
pub const CAMERA_TOP: u32 = G + 0xc5a;
pub const FLOOR: u32 = G + 0xc5c;
/// The round is over: bit 7 a draw by time, else a bit for each player who lost.
pub const OVER: u32 = G + 0xdd2;
/// Set while one fighter has hold of the other.
pub const HOLD: u32 = G + 0xdde;
/// The fighters in the order they were run in; while there is a hold, HOLD_ORDER.
pub const ORDER: u32 = G - 0x571a;
pub const HOLD_ORDER: u32 = G - 0x571e;
pub const PUSHED: u32 = G - 0x5678;
pub const TEXT_PRIORITY: u32 = G - 0x759c;
pub const HISCORE_NAME: u32 = G + 0x56a6;
pub const HISCORE: u32 = G + 0x571a;
pub const SPEED_SKIP: u32 = G + 0x61ca;
/// The object that shows text made of objects (its animation: the text).
pub const TEXT: u32 = G + 0x620e;
pub const SHADOW1: u32 = G - 0x5ef2;
pub const SHADOW2: u32 = G - 0x5e72;
/// Bits of y that objects keep: 3FF, or FF where there are no fighters.
pub const Y_MASK: u32 = G - 0x56d4;

/// Where the last two boxes compared were: x and y of the first, of the second.
pub const BOX_AT: u32 = G - 0x56fc;
/// Places the original only uses within one call; rewrites have no need of them.
pub const SCRATCH: [(u32, u32); 6] = [(G - 0x75cc, G - 0x75c8), (G - 0x56e6, G - 0x56e2), (G - 0x759a, G - 0x7586), (G - 0x56e0, G - 0x56d4), (G - 0x56d2, G - 0x56ce), (G - 0x56c0, G - 0x56bc)];
pub const SOUND_HEAD: u32 = G - 0x7586;
pub const SOUND_TAIL: u32 = G - 0x7584;
pub const SOUND_QUEUE: u32 = G - 0x7582;

/// Object list in object RAM; the last 201 entries are the HUD's, with a copy in graphics RAM.
pub const OBJ_LIST: u32 = 0x70_8000;
pub const HUD_LIST: u32 = 0x70_8fb0;
pub const HUD_COPY: u32 = 0x91_0000;

/// Fields of an object (fighters, shadows, projectiles, cameras).
pub mod obj {
    pub const ACTIVE: u32 = 0;
    pub const SHOWN: u32 = 1;
    pub const STATE: u32 = 2;
    /// 16.16, as is Y.
    pub const X: u32 = 6;
    pub const Y: u32 = 0xa;
    /// Line of the floor it stands on, for line scroll; 0 none.
    pub const DEPTH: u32 = 0xe;
    pub const LIST: u32 = 0x10;
    /// Facing right.
    pub const FLIP: u32 = 0x12;
    /// Position in the turn table, if `SPECIAL` is negative.
    pub const ANGLE: u32 = 0x11;
    /// Above 0: `PALETTE` is this object's palette. Below: it is drawn turned, and `PALETTE` is the size, 1/16 added each.
    pub const SPECIAL: u32 = 0x13;
    pub const PALETTE: u32 = 0x16;
    pub const FRAME_FLAGS: u32 = 0x14;
    pub const FRAME_TIME: u32 = 0x18;
    pub const ANIM: u32 = 0x1a;
    pub const TYPE: u32 = 0x20;
    /// 0 fighter.
    pub const KIND: u32 = 0x22;
    /// 0 scroll 2, 2 scroll 1, 4 scroll 3, 80 up: fixed to the screen.
    pub const LAYER: u32 = 0x25;
    /// Whose it is: 0 player 1.
    pub const PLAYER: u32 = 0x46;
    pub const HEALTH: u32 = 0x2a;
    pub const PRIORITY: u32 = 0x50;
    /// Moves the picture sideways, not the object.
    pub const SHIFT_X: u32 = 0x52;
    pub const HEALTH_LAST: u32 = 0x2c;
    /// Box tables: offsets to the lists for head, body, legs, attack, push.
    pub const BOXES: u32 = 0x34;
    pub const SPEED_X: u32 = 0x3c;
    pub const SPEED_Y: u32 = 0x3e;
    /// Taken off the speeds at each step.
    pub const BRAKE_X: u32 = 0x40;
    pub const BRAKE_Y: u32 = 0x42;
    pub const WORLD_X: u32 = 0x44;
    /// Fighters only: how good the computer plays, 0 up.
    pub const LEVEL: u32 = 0x58;
    /// Fighters only, from here on. 1 at the left screen edge, 2 at the right.
    pub const AT_WALL: u32 = 0x48;
    pub const THROWING: u32 = 0x63;
    pub const SHAKES: u32 = 0x5a;
    /// Distance to the opponent less both widths.
    pub const GAP: u32 = 0x182;
    pub const AIR: u32 = 0x181;
    /// How far it moved in this frame, 16.16.
    pub const MOVED_X: u32 = 0x1c4;
    pub const HEALTH_SHOWN: u32 = 0x1bc;
    pub const WIDTH: u32 = 0x1c2;
    pub const FACE_RIGHT: u32 = 0x1be;
    pub const METER_SHOWN: u32 = 0x2b3;
    pub const METER: u32 = 0x2b4;
    /// In a super move.
    pub const SUPER: u32 = 0x2b5;
    /// State and counters of the SUPER lettering.
    pub const SUPER_TEXT: u32 = 0x2b9;
    pub const PLAYER2: u32 = 0x381;
    /// 0: the computer plays it.
    pub const HUMAN: u32 = 0x38e;
    pub const WINS: u32 = 0x390;
    /// Stick (0-3: right, left, down, up) and buttons (4-6 punches, 8-10 kicks), now and last time.
    pub const INPUT: u32 = 0x392;
    pub const INPUT_LAST: u32 = 0x394;
    pub const CHARACTER: u32 = 0x391;
    /// What it is doing (see moves.rs), and how far it is in that: two steps.
    pub const DOING: u32 = 3;
    pub const STEP: u32 = 4;
    pub const STEP2: u32 = 5;
    /// Where the stick points: 0 left, 1 right, 2 or 3 neither; and what the walk shown is for.
    pub const WALK: u32 = 0x11;
    pub const WALK_SHOWN: u32 = 0x57;
    /// Table number 10 is used in place of the character's.
    pub const OLD: u32 = 0x3bd;
    /// The other fighter (low word of its address).
    pub const OTHER: u32 = 0x39e;
}
