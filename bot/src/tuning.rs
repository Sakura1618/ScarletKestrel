//! Global settings only. All geometry is relative to the firing line or the home base.
pub const FIRST_GROUP: usize = 20;
pub const WAVE_LIMIT: i32 = 36;
pub const RESERVE: i32 = 10;
pub const CONTACTS: usize = 2;
pub const DEPLOY_PERIOD: i32 = 24;
pub const DEPLOY_RADIUS2: i32 = 25;
pub const REORDER: i32 = 135;
pub const REDIRECT: i32 = 60;

// Width, setback, and arrival quorum at the turn.
pub const WIDTH: i32 = 18;
pub const BACK: i32 = 6;
pub const TURN: i32 = 16;
pub const DEPTH: i32 = 16;
pub const BAND: i32 = 5;
pub const QUORUM: usize = 4;
// Sample deployed weapons once per maneuver. A rearming weapon is evidence of recent fire.
pub const DRILL: i32 = 180;
pub const STEP: i32 = 132;
pub const RESUME: i32 = 36;
pub const SECURE: i32 = 600;
pub const ARMOR: usize = 5;
pub const EXPANSION_DEADLINE: i32 = 9600;

// Soviet and Yuri openers. Standard training and construction queues only.
pub const BARRACKS: i32 = 2;
pub const HOME_RIFLES: i32 = 14;
pub const FIELD_RIFLES: i32 = 110;
pub const COLUMN: usize = 5;
pub const MINERS: i32 = 1;
pub const SCREEN: i32 = 0;
pub const FIRST_SQUAD: usize = 38;
pub const SCOUTS: i32 = 1;
pub const PUSH_UNTIL: i32 = 9900;
pub const FOREIGN_LIMIT: i32 = 48;
pub const SUPPRESSION: i32 = 36;
pub const FIRE_TEAM: usize = 6;
pub const VOLLEY_FRAMES: i32 = 24;

pub const ENGINEERS: i32 = 0;
pub const INFILTRATE: i32 = 21;
pub const CAPTURE_D2: i32 = 625;
pub const FIRST_RAID: i32 = 0;
pub const YARD_WEIGHT: i32 = 48;

pub const NAVY_AFTER: i32 = 1800;
pub const SHIPS: usize = 0;
pub const HEAVY_FLEET: i32 = 1;

pub const FLIGHT: i32 = 0;
pub const AIR_SCREEN: i32 = 1;
pub const BOMBERS: usize = 5;
pub const AIR_PERIOD: i32 = 120;

pub const SPECIALISTS: i32 = 0;
pub const SPECIAL_AFTER: i32 = 9;

pub const EARLY_REFINERIES: i32 = 2;

pub const DRONES: i32 = 0;
pub const ORE_FIRST: i32 = 0;
pub const WAIT_MINES: i32 = 0;
pub const WALK: i32 = 0;
pub const SCOUT_DEADLINE: i32 = 4800;

pub const WHEEL: i32 = 0;
pub const OFFSET: i32 = 25;
pub const SETBACK: i32 = 12;
pub const FORM_UP: usize = 9;
pub const FREE_FIRE: i32 = 0;

pub const ESCORT_COUNT: i32 = 0;
pub const KEEP_MINING: i32 = 1;
pub const DEPART: i32 = 24;
pub const CONVOY_FRAMES: i32 = 6300;

pub const RICH_MINES: i32 = 1;
pub const OVERLAP: i32 = 240;

pub const CHARGE: i32 = 64;
pub const DRIVE: i32 = 36;

pub const BATTERY: i32 = 0;
pub const BATTERY_AFTER: i32 = 1;
pub const ESCORTS: i32 = 2;
