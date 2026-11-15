//! The Vision stage systems, one rule each: the client's chain (look, cone, history of the view, flag timer, shape, flags, seen memory, the looks handed on) and the server's block.

pub mod advance_flag_timer;
pub mod move_view_cone;
pub mod publish_player_looks;
pub mod remember_seen_squares;
pub mod remember_view_moment;
pub mod set_look_vector;
pub mod shape_view;
pub mod update_server_sight;
pub mod work_out_sight;
