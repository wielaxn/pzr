//! The health of the body: the parts' health, wounds, bleeding, regeneration, pain, bandages, wound infection and the losses the moodle
//! levels cause, one rule per module (spec injury-medicine, player-danger DG11 to DG13).

pub mod bandage_life;
pub mod bleeding;
pub mod body_state;
pub mod danger_options;
pub mod food_eaten_timer;
pub mod general_losses;
pub mod injury_moodles;
pub mod new_wound;
pub mod overall;
pub mod pain_statistic;
pub mod script_wounds;
pub mod part_loss;
pub mod part_weights;
pub mod regeneration;
pub mod sick_moodle;
pub mod treatment;
pub mod update;
pub mod wound_infection;
pub mod zombie_infection;
pub mod wound_kinds;
pub mod wound_times;
