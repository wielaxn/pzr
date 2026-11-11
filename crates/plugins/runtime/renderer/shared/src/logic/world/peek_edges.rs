//! Which sides of the player's square sight passes across, for the look-in (spec `spec/render/cutaway.md` C8): the edge test of `pz-vision`, so
//! the cut-away does not keep a second copy of the rule that doors, windows, walls and curtains follow.

use pz_vision::{DiagonalTest, SightSquares, StepRules};
use pz_world::{SquareArea, SquarePos};

use super::RenderWorld;
use super::cutaway::Player;
use super::cutaway::peek::{OpenSides, Side};
use super::player_sight::level_sight_squares;

/// C8: the sides of the player's square that sight passes across from the neighbour into his square.
pub fn open_sides_of(
	world: &RenderWorld<'_>,
	player: &Player,
) -> OpenSides {
	let own = SquarePos::new(player.x.floor() as i32, player.y.floor() as i32, player.level);
	let around = SquareArea::new((own.x - 1, own.y - 1), (own.x + 2, own.y + 2));
	let sights = level_sight_squares(world, around, player.level);
	let rules = StepRules::new(&sights, DiagonalTest::BothSides, false);
	let Some(here) = sights.square(own) else {
		return OpenSides::default();
	};
	Side::IN_ORDER.into_iter().fold(OpenSides::default(), |open, side| {
		let (x, y, z) = side.of((own.x, own.y, own.z));
		let passes = sights
			.square(SquarePos::new(x, y, z))
			.is_some_and(|neighbour| !rules.step(neighbour, here).is_blocked());
		if passes {
			open.with(side)
		} else {
			open
		}
	})
}
