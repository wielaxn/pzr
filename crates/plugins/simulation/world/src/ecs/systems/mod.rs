//! The systems of the World stage, in the order they run; each does one thing.
//!
//! Damage asked of doors and windows is taken from their health and breaks them, requests for state changes become recorded edits, the recorded edits are applied at the boundary, and the chunks the tick needs are
//! made and the ones nothing needs are let go.

pub mod apply_object_damage;
pub mod apply_world_edits;
pub mod make_demanded_chunks;
pub mod record_state_changes;
pub mod release_unneeded_chunks;
