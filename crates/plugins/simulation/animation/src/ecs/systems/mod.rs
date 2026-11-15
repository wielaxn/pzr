//! The systems of the Animation stage, one rule each, in the order they run.

pub mod advance_tracks;
pub mod apply_falls;
pub mod apply_traversal_events;
pub mod apply_traversal_states;
pub mod apply_wall_hits;
pub mod choose_nodes;
pub mod collect_window_events;
pub mod end_vaults;
pub mod evaluate_action_states;
pub mod extract_root_motion;
pub mod fire_node_events;
pub mod hold_body_without_nodes;
pub mod hold_flags_while_alive;
pub mod mix_drawn_poses;
pub mod mix_poses;
pub mod player_animation_variables;
pub mod publish_clip_speed;
pub mod run_window_states;
pub mod set_animator_layers;
pub mod set_look_angle;
pub mod set_twist_switch;
pub mod start_vaults;
pub mod start_window_tasks;
pub mod step_twist_angles;
pub mod update_nodes;
