//! Which square a position lies on.

use crate::types::Cell;

/// The square a position lies on (PK16): the floor of each coordinate, so a position on an edge belongs to the larger square.
pub fn cell_of(position: (f64, f64)) -> Cell {
	(position.0.floor() as i32, position.1.floor() as i32)
}
