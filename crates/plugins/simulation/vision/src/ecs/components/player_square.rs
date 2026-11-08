//! Where a connected player stands, for the server's block.

use pz_world::SquarePos;

/// The square and level a connected player stands on; the server's block follows it. Written before the Vision stage by whoever
/// moves the player.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlayerSquare(pub SquarePos);
