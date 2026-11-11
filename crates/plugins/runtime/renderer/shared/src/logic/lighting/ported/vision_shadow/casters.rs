//! What blocks the player's sight in an area of one level: the edges where a square's sight is stopped by what is to its north or west, and the solid
//! squares (`vision-darkening.md` VD7; the rules are `vision.md` V1 and V2, shared with the line of sight through `pz-vision`). Track P.

use pz_vision::{DiagonalTest, LineResult, SightSquares, StepRules};
use pz_world::{Level, SquareArea, SquareFlags, SquarePos};

use crate::world::RenderWorld;
use crate::world::level_sight_squares;

/// A wall piece: the segment between two corners of squares, in map squares.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Edge {
	from: (f64, f64),
	to: (f64, f64),
}

impl Edge {
	pub fn new(
		from: (f64, f64),
		to: (f64, f64),
	) -> Edge {
		Edge {
			from,
			to,
		}
	}

	pub fn from(&self) -> (f64, f64) {
		self.from
	}

	pub fn to(&self) -> (f64, f64) {
		self.to
	}
}

/// The sight-blocking edges and squares of an area.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct ShadowCasters {
	pub edges: Vec<Edge>,
	pub squares: Vec<(i32, i32)>,
}

impl ShadowCasters {
	/// What blocks sight on `level` over `area`. For every square that is not itself solid, the edge to its north neighbour and the edge to its west
	/// neighbour count when sight does not pass them (a wall, a shut door, a shut curtain, or a solid or sight-blocking neighbour); a square counts where
	/// something solid or sight-blocking is.
	pub fn read(
		world: &RenderWorld<'_>,
		area: SquareArea,
		level: Level,
	) -> ShadowCasters {
		let sights = level_sight_squares(world, area, level);
		let rules = StepRules::new(&sights, DiagonalTest::BothSides, false);
		let mut casters = ShadowCasters::default();
		for y in area.low.1..area.high.1 {
			for x in area.low.0..area.high.0 {
				let Some(here) = sights.square(SquarePos::new(x, y, level)) else {
					continue;
				};
				if blocks_as_a_square(here.flags) {
					casters.squares.push((x, y));
					continue;
				}
				let (fx, fy) = (f64::from(x), f64::from(y));
				let stopped = |dx: i32, dy: i32| {
					sights
						.square(SquarePos::new(x + dx, y + dy, level))
						.is_some_and(|there| rules.step(here, there) == LineResult::Blocked)
				};
				if stopped(0, -1) {
					casters.edges.push(Edge::new((fx, fy), (fx + 1.0, fy)));
				}
				if stopped(-1, 0) {
					casters.edges.push(Edge::new((fx, fy), (fx, fy + 1.0)));
				}
			}
		}
		casters
	}
}

fn blocks_as_a_square(flags: SquareFlags) -> bool {
	!flags.has(SquareFlags::TRANS)
		&& (flags.has(SquareFlags::SOLID) || flags.has(SquareFlags::BLOCKS_SIGHT))
}
