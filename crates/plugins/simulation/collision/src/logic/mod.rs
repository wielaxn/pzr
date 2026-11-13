//! The pure rules of the collision.
//!
//! - [`cells`]: which square a position lies on (PK16).
//! - [`clearance`]: keeping the character off the lines of walls (an extra, off in the faithful profile).
//! - [`move_test`]: whether a character may move from a square to a neighbour, side or diagonal (PK2, PK5).
//! - [`square_entry`]: whether the objects of a square stop a character entering it, with the see-through-solid exception (OB1, OB2).
//! - [`step`]: the step against the edges and squares, and the sliding along them (PK1, PK3, PK4).
//! - [`separation`]: characters pushing each other apart (PK10, PK11).
//! - [`wall_hit`]: when a sprint into a wall throws the player down (PK8).

pub mod cells;
pub mod clearance;
pub mod move_test;
pub mod separation;
pub mod square_entry;
pub mod step;
pub mod wall_hit;

#[cfg(test)]
pub(crate) mod test_grid;
