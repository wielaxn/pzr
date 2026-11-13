//! The fixed numbers of the natural climate (spec calendar-climate C2 and C4; "the lag constants in C4 are fixed numbers, not options").

/// C2: hours per unit of noise of the air mass, by the sandbox `Rain` option 1 to 5. Only 3 is measured; the others are source only.
pub const AIR_MASS_PERIOD_HOURS: [f64; 5] = [300.0, 240.0, 166.0, 145.0, 120.0];
/// The `Rain` option the world has when nothing sets it.
pub const DEFAULT_RAIN_OPTION: u8 = 3;
/// C2: the air-mass temperature is the air-mass noise this many hours earlier.
pub const AIR_MASS_TEMPERATURE_LAG_HOURS: f64 = 48.0;
/// C4.1: how many degrees one unit of air-mass temperature moves the base temperature.
pub const AIR_MASS_TEMPERATURE_WEIGHT: f64 = 8.0;
/// C4.2: the base temperature is raised by this much.
pub const TEMPERATURE_BASE_LIFT: f64 = 1.0;
/// C4.2: degrees the air is cooler than the base by the lack of day heat (the day lag) and by the night's cold (the night lag).
pub const DAY_LAG_COOLING: f64 = 5.0;
pub const NIGHT_LAG_COOLING: f64 = 5.0;
/// C4.2: the air lags the sun by this many hours.
pub const AIR_LAG_BEHIND_SUN_HOURS: f64 = 4.0;
/// C4.3: night strength is twice the night hump, held at 1.
pub const NIGHT_PER_HUMP: f64 = 2.0;
/// C4.4: how much of the daylight strength the season's day share and the wind take away.
pub const DAY_SHARE_DIMMING: f64 = 0.15;
pub const WIND_DIMMING: f64 = 0.2;
/// C4.5: the wind intensity's noise rate (hours per unit), its ceiling, the day share's damping, and the angle noises' rates.
pub const WIND_NOISE_PERIOD_HOURS: f64 = 40.0;
pub const WIND_CEILING: f64 = 0.65;
pub const WIND_DAY_SHARE_DAMPING: f64 = 0.4;
pub const WIND_ANGLE_INTENSITY_PERIOD_HOURS: f64 = 80.0;
/// C4.6: the temperature that humidity is measured against (degrees) and the span it is spread over.
pub const HUMIDITY_REFERENCE_TEMPERATURE: f64 = 45.0;
pub const HUMIDITY_TEMPERATURE_SPAN: f64 = 90.0;
/// C4.6: how much humidity one unit of fog adds.
pub const FOG_HUMIDITY_WEIGHT: f64 = 0.6;
/// C4.7 (source only): cloud is twice the wind, and the night takes this share of it away.
pub const CLOUD_PER_WIND: f64 = 2.0;
pub const NIGHT_CLOUD_DIMMING: f64 = 0.5;
/// T4: wind speed in km/h per unit of wind intensity.
pub const WIND_KPH_PER_INTENSITY: f64 = 120.0;
/// The channels' range: temperature in degrees; view distance in squares.
pub const TEMPERATURE_RANGE: (f32, f32) = (-80.0, 80.0);
pub const VIEW_DISTANCE_RANGE: (f32, f32) = (0.0, 100.0);
pub const WIND_ANGLE_INTENSITY_RANGE: (f32, f32) = (-1.0, 1.0);
pub const UNIT_RANGE: (f32, f32) = (0.0, 1.0);
