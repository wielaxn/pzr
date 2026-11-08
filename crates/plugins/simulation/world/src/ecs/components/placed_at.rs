use crate::view::SquarePos;

/// Where the object stands. It never moves, so this is also how an entity query finds the objects of a square.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlacedAt(pub SquarePos);
