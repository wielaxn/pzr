//! The pure rules of the world, with their tests: what a chunk holds, how a
//! world is built for a seed, the object state rules, the edit machinery and the views that read it.

pub mod basements;
pub mod build;
pub mod chunk_window;
pub mod edit;
pub mod erosion;
#[cfg(any(test, feature = "testing"))]
pub mod fake;
pub mod intensity_noise;
pub mod map;
pub mod object_highlight;
pub mod object_state;
pub mod object_swing;
pub mod objects;
pub mod roof_floors;
pub mod rooms;
pub mod shutoff;
pub mod spawn_draw;
pub mod terrain;
pub mod tiles;
pub mod view;
pub mod zombie_free;
pub mod zombie_map;
