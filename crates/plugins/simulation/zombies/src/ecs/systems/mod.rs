//! The systems of the Zombies stage, in the order they run (ecs.md 17.7); each does one thing.
//!
//! The order is the order of the rules for one zombie: take the route answers, drop a target out of reach, notice a player or hear a
//! sound while free, decide the goal, then walk or ask for a route by what the zombie is doing, and hand on the requests and sounds.

pub mod advance_fights;
pub mod apply_goal_changes;
pub mod apply_moves;
pub mod apply_population_changes;
pub mod choose_actions;
pub mod collect_players;
pub mod collect_route_answers;
pub mod decide_goal;
pub mod down_the_dead;
pub mod drop_lost_targets;
pub mod dress_zombies;
pub mod equip_fighters;
pub mod follow_routes;
pub mod give_population_wanders;
pub mod hurt_zombies;
pub mod land_bites;
pub mod move_fighters;
pub mod perceive_hearing;
pub mod perceive_sight;
pub mod plan_routes;
pub mod post_zombie_sounds;
pub mod publish_melee_targets;
pub mod publish_state_names;
pub mod read_loaded_chunks;
pub mod read_zombies_outside;
pub mod receive_route_answers;
pub mod slow_attacked;
pub mod start_wanders;
pub mod store_route_tickets;
pub mod submit_route_requests;
pub mod take_fight_reports;
pub mod take_sounds;
pub mod thump_objects;
pub mod update_population;
pub mod wound_landed_victims;
