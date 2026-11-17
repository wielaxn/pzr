//! The pure rules of the collision.
//!
//! - [`cells`]: which square a position lies on (PK16).
//! - [`clearance`]: keeping the character off the lines of walls (an extra, off in the faithful profile).
//! - [`floor`]: the highest floor or stairs surface under a place, and the stairs piece on a square (TF1, PL-M4).
//! - [`move_test`]: whether a character may move from a square to a neighbour, side or diagonal (PK2, PK5).
//! - [`square_entry`]: whether the objects of a square stop a character entering it, with the see-through-solid exception (OB1, OB2).
//! - [`stairs`]: the height on a stairs piece and the slower step there (PL-M3, PL-M4).
//! - [`stairs_exit`]: the level a step off the top of a stairs is tested on (the stairwell's walls are not in its way).
//! - [`step`]: the step against the edges and squares, and the sliding along them (PK1, PK3, PK4).
//! - [`separation`]: characters pushing each other apart (PK10, PK11).
//! - [`vault`]: the step that a low fence stops on one axis alone, and what lies beyond it (TF7).
//! - [`wall_hit`]: when a sprint into a wall throws the player down (PK8).

pub mod cells;
pub mod clearance;
pub mod floor;
pub mod move_test;
pub mod separation;
pub mod square_entry;
pub mod stairs;
pub mod stairs_exit;
pub mod step;
pub mod vault;
pub mod wall_hit;

#[cfg(test)]
pub(crate) mod test_grid;
