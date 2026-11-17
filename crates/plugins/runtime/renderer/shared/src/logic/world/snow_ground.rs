//! The snow on the ground of a picture (spec weather-draw.md WD10, ledger `render.weather.snowground.001`): the snow tiles of the squares that
//! carry snow at a snow target. A full tile where the erosion's layered noise at the square is at most the target; an edge tile from the
//! squares round it otherwise.

use pz_world::{SnowGroundNoise, SquareFlags, SquarePos, WorldView};

use crate::weather::{Side, edge_tiles, full_tile, is_full_snow, tile_name, variant_at};

/// The levels above a square searched for a floor over it (a roof, a porch).
const LEVELS_SEARCHED_ABOVE: i32 = 4;
const WATER_MARK: &str = "water";

/// The snow target (0 to 100) of the ground and the noise that spreads it.
#[derive(Clone, Copy)]
pub struct SnowGround<'a> {
	target: i32,
	noise: &'a SnowGroundNoise,
}

impl<'a> SnowGround<'a> {
	pub fn new(
		target: i32,
		noise: &'a SnowGroundNoise,
	) -> SnowGround<'a> {
		SnowGround {
			target,
			noise,
		}
	}

	fn is_full(
		&self,
		x: i32,
		y: i32,
	) -> bool {
		is_full_snow(self.noise.at(x, y), self.target)
	}

	/// The names of the snow tiles of the square at `(x, y)` on the ground level, in drawing order; none when it cannot carry snow or no
	/// square round it does.
	pub fn tiles_of(
		&self,
		view: &dyn WorldView,
		x: i32,
		y: i32,
	) -> Vec<String> {
		if !can_carry_snow(view, x, y) {
			return Vec::new();
		}
		let variant = variant_at(x, y);
		if self.is_full(x, y) {
			return vec![tile_name(full_tile(variant))];
		}
		let snowy = Side::ALL.map(|side| {
			let (dx, dy) = side.neighbour();
			can_carry_snow(view, x + dx, y + dy) && self.is_full(x + dx, y + dy)
		});
		edge_tiles(snowy, variant).into_iter().map(tile_name).collect()
	}
}

/// Whether the ground square has a solid floor that is not water, no room and no floor over it.
fn can_carry_snow(
	view: &dyn WorldView,
	x: i32,
	y: i32,
) -> bool {
	let pos = SquarePos::new(x, y, 0);
	let Some(square) = view.square(pos) else {
		return false;
	};
	if !square.flags().has(SquareFlags::SOLID_FLOOR) || view.room_at(pos).is_some() {
		return false;
	}
	let tiles = view.tiles();
	if square.objects().any(|object| tiles.name(object.sprite()).contains(WATER_MARK)) {
		return false;
	}
	!(1..=LEVELS_SEARCHED_ABOVE).any(|above| {
		view.square(SquarePos::new(x, y, above))
			.is_some_and(|over| over.flags().has(SquareFlags::SOLID_FLOOR))
	})
}
