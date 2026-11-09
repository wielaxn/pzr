//! The camera's rules, with no scheduler.
//!
//! The stock camera's rules are one function per rule over plain numbers ([`offsets`], [`pointer`], [`aim_gate`], [`pan_target`],
//! [`pan_motion`], [`pan_source`], [`pan_vehicle`], [`pan_joypad`], [`zoom_list`], [`zoom_state`], [`auto_zoom`], [`view_geometry`],
//! [`rules`]); the free viewer camera of this client (our own tool, not the original's) is [`camera`] with its [`zoom`] steps.

pub mod actions;
pub mod aim_gate;
pub mod aim_point;
pub mod auto_zoom;
pub mod camera;
pub mod client_keys;
pub mod offsets;
pub mod pan_joypad;
pub mod pan_motion;
pub mod pan_source;
pub mod pan_target;
pub mod pan_vehicle;
pub mod pointer;
pub mod rules;
pub mod stock_keys;
pub mod view_geometry;
pub mod zoom;
pub mod zoom_list;
pub mod zoom_state;
