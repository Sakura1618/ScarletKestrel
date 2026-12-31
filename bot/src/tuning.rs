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
pub const FOREIGN_LIMIT: i32 = 52;
pub const SUPPRESSION: i32 = 36;
pub const FIRE_TEAM: usize = 6;
pub const VOLLEY_FRAMES: i32 = 24;

pub const NAVY_AFTER: i32 = 14500;
pub const SHIPS: usize = 1;
pub const HEAVY_FLEET: i32 = 1;
pub const FLEET_FIRST: i32 = 0;
pub const DOCK_PATIENCE: usize = 8;

pub const EARLY_REFINERIES: i32 = 2;

pub const ORE_FIRST: i32 = 0;
pub const WAIT_MINES: i32 = 0;
pub const WALK: i32 = 0;
pub const SCOUT_DEADLINE: i32 = 6000;

pub const WHEEL: i32 = 1;
pub const OFFSET: i32 = 25;
pub const BYPASS_OFFSET: i32 = 28;
pub const SETBACK: i32 = 12;
pub const FORM_UP: usize = 9;
pub const FREE_FIRE: i32 = 0;

pub const RICH_MINES: i32 = 1;
pub const OVERLAP: i32 = 1000;

// Composition is decided from our opening MCV and observed pressure.
pub const ALLIED_PUSH: i32 = 9000;
pub const YURI_PUSH: i32 = 10500;
pub const YURI_HOME: i32 = 8;
pub const YURI_FIELD: i32 = 86;
pub const YURI_SQUAD: usize = 18;
pub const SOVIET_WHEEL: i32 = 0;
pub const YURI_WHEEL: i32 = 3;

pub const ALLIED_MINES: i32 = 1;
pub const WELL_REFINERIES: i32 = 2;
pub const WELL_SQUAD: usize = 20;
pub const WELL_RADIUS2: i32 = 25;
pub const SCREEN_RADIUS2: i32 = 29;
pub const SCREEN_SQUAD: usize = 20;
pub const GI_RESERVE: i32 = 12;
pub const ALLIED_RESUME: i32 = 5200;

pub const GI_FIRE: i32 = 0;
pub const SIGHT_RANGE: i32 = 0;
pub const MARGIN: i32 = 2;

pub const MIX_AT: i32 = 3;

pub const ALLIED_MIX: i32 = 2;
pub const YURI_MIX: i32 = 2;
pub const YURI_MIX_HEAVY: i32 = 2;

pub const OIL_LIMIT: i32 = 1;
pub const OIL_RANGE: i32 = 576;
pub const OIL_HOLD: i32 = 1;

pub const AIM_STYLE: i32 = 1;
pub const VOLLEYS: i32 = 1;
pub const LEAD: i32 = 6;

pub const YURI_BARRACKS: i32 = 2;
pub const YURI_REINFORCE: i32 = 2;
pub const YURI_MINES: i32 = 1;
pub const REPLAN_UNTIL: i32 = 3000;

pub const REPLACE_BY: i32 = 9400;

pub const YURI_REPLACE: i32 = 9000;
pub const RUSH_SQUAD: usize = 22;
pub const COVERED_GROUP: usize = 28;
pub const SCREEN_MODE: i32 = 2;
pub const COLUMN_AIM: i32 = 4;
pub const RELIEF_FUND: i32 = 0;
pub const HEAVY_CONTACTS: i32 = 2;
pub const ARMED_MINERS: i32 = 1;
pub const ARMOR_CONFIRM: i32 = 84;
pub const OBJECTIVE_ONLY: i32 = 1;
pub const MOTOR: i32 = 0;
pub const MOTOR_AFTER: i32 = 22;
pub const MOTOR_LIMIT: i32 = 3;
pub const MOTOR_UNTIL: i32 = 12800;
pub const MOTOR_RESERVE: i32 = 38;
pub const TRACKS: i32 = 0;
pub const PLATOON_GAP: i32 = 0;
pub const PLATOON_SHARE: usize = 42;
pub const PLATOON_ENTRY: i32 = 0;
pub const TRACK_PERIOD: i32 = 24;
pub const TRACK_FOCUS: i32 = 36;
pub const TRACK_DISTANCE: i32 = 4;
pub const TRACK_STEP: i32 = 2;
pub const INCLUDE_MINERS: i32 = 0;
pub const MASS_PERCENT: i32 = 140;
pub const MASS_STYLE: i32 = 2;
pub const ADVANCE_GROUP: usize = 26;
pub const PIVOT_GROUP: usize = 38;
pub const REINFORCED_GROUP: usize = 28;
pub const RUSH_MINES: i32 = 1;
pub const RUSH_END: i32 = 18000;
pub const RUSH_LIMIT: i32 = 200;

pub const SOVIET_REPLACE: i32 = 9000;

pub const FAST_SCREEN: i32 = 3;
pub const FAST_AFTER: i32 = 10;
pub const SCREEN_DELAY: i32 = 540;

pub const ARMOR_RESERVE: i32 = 1050;
pub const THICK_LINE: usize = 1;

pub const CLEAR_DELAY: i32 = 300;
pub const RELIEF: usize = 12;
pub const AFTER_BREACH: i32 = 1;

pub const BLIND: i32 = 0;

pub const MUSTER_GAP: i32 = 11;
pub const MUSTER_SHARE: usize = 42;

pub const GROUND_MINES: i32 = 3;
pub const HARVEST_MIN: i32 = 300;

pub const RHINO_RESERVE: i32 = 900;

pub const EARLY_WARNING: i32 = 0;
pub const PIN_FIRE: i32 = 0;
pub const IGNORE_POST: i32 = 0;

pub const EMERGENCY: i32 = 0;

pub const LIQUIDATE: i32 = 8;
pub const REPLACEMENT_CAP: i32 = 360;
pub const REINFORCED_SQUAD: usize = 31;

pub const PRIORITY: i32 = 1;
pub const FOCUS_FRAMES: i32 = 24;
pub const FIRE_MARGIN: i32 = 75;
pub const RUN_UP: i32 = 6;
pub const REST: i32 = 0;
pub const CLASSIFY: i32 = 1;
pub const URBAN_SQUAD: usize = 25;
pub const URBAN_ROUTE: i32 = 3;
// 0 coordinated volleys, 1 direct attack, 2 protect units in mid-reload.
pub const OPEN_STYLE: i32 = 2;
pub const TOWN_STYLE: i32 = 2;
pub const ARMED_LINE: i32 = 4;
pub const HARD_GROUP: usize = 31;
pub const HARD_GAP: i32 = 11;
pub const HARD_DANGER: i32 = 7;
pub const HARD_SHARE: usize = 42;
pub const HARD_STYLE: i32 = 0;
pub const SHELTER_WEIGHT: i32 = 0;

pub const ENGINEERS: i32 = 2;
pub const INFILTRATE: i32 = 48;
pub const WELL_ENGINEERS: i32 = 3;
pub const WELL_INFANTRY: i32 = 38;
pub const ENGINEER_GAP: i32 = 2;
pub const ENGINEER_RESERVE: i32 = 350;
pub const CAPTURE_D2: i32 = 400;
pub const FIRST_RAID: i32 = 0;

pub const BRAWL: i32 = 1;
pub const BRAWL_REPLAN: i32 = 1;
pub const BRAWL_OIL: i32 = 0;
pub const CONSCRIPT_OIL: i32 = 1;
pub const YURI_WELL: i32 = 1;
pub const WELL_SCREEN: i32 = 16;
pub const OIL_AFTER: i32 = 0;
pub const LATE_PRESSURE: i32 = 1;
pub const INITIATE_GROUP: usize = 21;
pub const INITIATE_ROUTE: i32 = 0;
pub const INITIATE_FIRE: i32 = 6;
pub const BUILDUP_GROUP: usize = 28;
pub const BUILDUP_FIRE: i32 = 1;
pub const INITIATE_GAP: i32 = 0;
