//! What a promoted object's entity holds.

mod current_state;
mod placed_at;
mod world_object;

pub use current_state::{CurrentState, entity_state_of};
pub use placed_at::PlacedAt;
pub use world_object::WorldObject;
