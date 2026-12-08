//! The systems of the Characters and Movement stages, in the order they run; each does one thing.
//!
//! Characters stage, the rules of one body update in their order: `set_carry_limit` (the most a character can carry, from Strength and
//! the previous update's moodles), `refresh_moodles` (the levels from the statistics as they stand), `set_heavy_load_level` (against the
//! limit just set), `remember_moodle_weight_reduction` (for the next update's limit), `update_body_health` (the parts, bleeding, wound infection and the
//! losses the moodle levels cause), `count_hours_survived` and `update_zombie_infection` (the infection's start, its health curve and its end), `update_body_stats` (the statistics move).
//! Movement stage: `raise_short_deep_wounds`, `set_speed_variables`, `decay_added_pain`, `update_pain_statistic`.
//!
//! A character is updated by every system in turn instead of by one function in turn; no rule reads another character, so the result
//! per character is the old one.

pub mod count_hours_survived;
pub mod decay_added_pain;
pub mod kill_the_dying;
pub mod raise_short_deep_wounds;
pub mod refresh_moodles;
pub mod remember_moodle_weight_reduction;
pub mod set_carry_limit;
pub mod set_heavy_load_level;
pub mod set_speed_variables;
pub mod update_body_health;
pub mod update_body_stats;
pub mod update_pain_statistic;
pub mod update_zombie_infection;
