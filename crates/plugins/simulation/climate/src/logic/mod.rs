//! The pure rules of the in-game clock, the calendar and the climate: no resources, no scheduler. `clock` is from `pz-sim`; the world-age
//! arithmetic it needs sits in `age`, the part of the old item aging file that the clock shares. The climate's rules (spec calendar-climate
//! C1 to C5) are `natural_climate` over the noise, the cosine shapes and the season's values.

pub mod age;
pub mod clock;
pub mod day_calendar;
pub mod day_of_year;
pub mod day_season;
pub mod error;
pub mod hump;
pub mod java_random;
pub mod moon_phase;
pub mod natural_climate;
pub mod noise_offsets;
pub mod season_day;
pub mod season_fit;
pub mod season_of_date;
pub mod simplex_noise;
pub mod simplex_permutation;
pub mod start_options;
pub mod temperature_setting;
pub mod tunables;
pub mod view_distance;
pub mod wind_angle;
