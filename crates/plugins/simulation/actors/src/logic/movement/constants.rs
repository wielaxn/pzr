//! The numbers of the movement rules, each with the spec rule and how it was measured. None of them is in a Lua table
//! (spec tunable-constants): they are engine constants.

// V1: base speed.
/// The base speed of a healthy character with no load: measured 0.8.
pub const HEALTHY_BASE_SPEED: f32 = 0.8;
/// V1: speed lost for each endurance moodle level (36 cases).
pub const SPEED_LOST_PER_ENDURANCE_LEVEL: f32 = 0.15;
/// V1: speed lost for each heavy-load moodle level (23 cases).
pub const SPEED_LOST_PER_HEAVY_LOAD_LEVEL: f32 = 0.15;
/// V5: speed lost for each injured torso, head or neck part (58 cases).
pub const SPEED_LOST_PER_INJURED_TORSO_PART: f32 = 0.1;
/// V1: speed gained for each bandaged torso, head or neck part, injured or not.
pub const SPEED_GAINED_PER_BANDAGED_TORSO_PART: f32 = 0.05;
/// V1: the left upper leg's added pain slows the character only above this (30 cases).
pub const LEG_PAIN_FREE: f32 = 20.0;
/// V1: the pain above the free amount is divided by this and taken off the speed.
pub const LEG_PAIN_DIVISOR: f32 = 100.0;
/// V8: adrenaline gains `(panic level + 1)` over this when the panic moodle is at its third level or higher (20 cases).
pub const ADRENALINE_DIVISOR: f32 = 20.0;
/// V8: the panic moodle level from which the adrenaline junkie speeds up.
pub const ADRENALINE_FROM_PANIC_LEVEL: u8 = 3;

// V1, V2: the shoe-and-bag factor shapes the base speed.
/// V1: the factor's distance from 1 is halved and taken off.
pub const FACTOR_DISTANCE_SHARE: f32 = 0.5;

// V2: walk and run.
/// V2: the walk variable drops the shoe factor when the walk injury is larger than this in size.
pub const WALK_INJURY_SIZE_FOR_FULL_SPEED: f32 = 0.1;
/// V2: the run variable takes the base speed down by this before the factor.
pub const RUN_SPEED_REDUCTION: f32 = 0.15;
/// V2: each Sprinting level adds this much to the run variable (11 levels, 22 cases).
pub const RUN_SPEED_PER_SPRINTING_LEVEL: f32 = 1.0 / 20.0;
/// V2: the walk injury's size divided by this is taken off the run variable.
pub const RUN_INJURY_DIVISOR: f32 = 1.5;
/// V2: the walk and run variables never exceed this.
pub const SPEED_VARIABLE_CEILING: f32 = 1.0;

// V3: shoes.
/// V3: the shoe factor with no shoes, or ruined ones (3 cases).
pub const UNSHOD_FACTOR: f32 = 0.85;
/// V3: the shoe factor with sound shoes.
pub const SHOD_FACTOR: f32 = 1.0;

// V4: bags.
/// V4: a bag's load share: `1 + contents / (2 * capacity)`; this is the 2.
pub const BAG_LOAD_DIVISOR: f32 = 2.0;

// V12: idle.
/// V12: the idle variable with full endurance (measured 0.01).
pub const IDLE_VARIABLE_BASE: f32 = 0.01;
/// V12: the idle variable rises by this for each endurance level (0.26, 0.51, 0.76, 1.01).
pub const IDLE_VARIABLE_PER_ENDURANCE_LEVEL: f32 = 0.25;

// Levels (V1).
/// V1: endurance level 1 to 4 at or below these values of the statistic.
pub const ENDURANCE_LEVEL_LIMITS: [f32; 4] = [0.75, 0.5, 0.25, 0.1];
/// V1: heavy-load level 1 above the limit; levels 2, 3 and 4 from these shares of it.
pub const HEAVY_LOAD_LEVEL_SHARES: [f32; 3] = [1.25, 1.5, 1.75];

// V6: leg injuries.
/// V6: a bite adds its time over this.
pub const BITE_DIVISOR: f32 = 20.0;
/// V6: a scratch counts only above this time.
pub const SCRATCH_TIME_MINIMUM: f32 = 2.0;
/// V6: a cut counts only above this time.
pub const CUT_TIME_MINIMUM: f32 = 5.0;
/// V6: a foot with a burn above this time starts from the foot value.
pub const FOOT_BURN_TIME_MINIMUM: f32 = 5.0;
/// V6: a hurt foot starts from this value, 0.7 when stitched.
pub const FOOT_START_VALUE: f32 = 1.0;
pub const FOOT_STITCHED_VALUE: f32 = 0.7;
/// V6: a bandaged foot keeps this share, a bandaged leg part half.
pub const FOOT_BANDAGED_SHARE: f32 = 0.7;
pub const BANDAGED_SHARE: f32 = 0.5;
/// V6: a fracture replaces the value: 0.4, 0.7 above fracture time 10 and 1.0 above 20.
pub const FRACTURE_VALUE: f32 = 0.4;
pub const FRACTURE_VALUE_LONG: f32 = 0.7;
pub const FRACTURE_VALUE_LONGEST: f32 = 1.0;
pub const FRACTURE_TIME_LONG: f32 = 10.0;
pub const FRACTURE_TIME_LONGEST: f32 = 20.0;
/// V6: a splint takes this off the fracture value, and its factor over 10 up to the limit.
pub const SPLINT_FIXED_RELIEF: f32 = 0.2;
pub const SPLINT_FACTOR_DIVISOR: f32 = 10.0;
pub const SPLINT_RELIEF_LIMIT: f32 = 0.8;
/// V6: a bullet makes the part's value 1.
pub const BULLET_VALUE: f32 = 1.0;
