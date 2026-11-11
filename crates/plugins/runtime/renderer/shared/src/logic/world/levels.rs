//! Which levels are drawn (spec render.visibility.levels.001, render.visibility.building.001;
//! `spec/render/visibility.md` L1, B1, B3).
//!
//! A player on level z sees levels 0 to z. Levels above are drawn only as part of a building that is not
//! collapsed. A building collapses when the player's square is in one of its rooms; it then draws nothing above
//! the player's level. A doorway square has no room, so it counts as outside and collapses nothing.
//! A player below the ground (a basement) sees nothing above his level at all (cutaway.md C29).

use pz_world::{BuildingId, SquarePos, WorldView};

use super::RenderWorld;

/// What is drawn above the player's level.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LevelPlan {
	pub player_level: i32,
	/// B1: the building the player is inside, which draws nothing above the player's level.
	pub collapsed_building: Option<BuildingId>,
}

/// The plan for a player on a square.
pub fn plan_levels(
	world: &RenderWorld<'_>,
	x: i32,
	y: i32,
	level: i32,
) -> LevelPlan {
	LevelPlan {
		player_level: level,
		collapsed_building: world.view().building_at(SquarePos::new(x, y, level)),
	}
}

impl LevelPlan {
	/// C29: the highest level any square is drawn on: below the ground it is the camera's own level, otherwise `top_level`.
	pub fn highest_level_drawn(
		&self,
		top_level: i32,
	) -> i32 {
		if self.is_underground() {
			self.player_level
		} else {
			top_level
		}
	}

	fn is_underground(&self) -> bool {
		self.player_level < GROUND_LEVEL
	}

	/// Whether the square at (x, y) on `level` is drawn.
	pub fn draws(
		&self,
		world: &RenderWorld<'_>,
		x: i32,
		y: i32,
		level: i32,
	) -> bool {
		if level <= self.player_level {
			return true;
		}
		if self.is_underground() {
			return false;
		}
		match self.collapsed_building {
			Some(building) => !building_covers(world.view(), building, x, y),
			None => true,
		}
	}
}

/// Whether the square lies over the building: over a room of it on any level, or within one square of its bounds (cutaway.md C7, C15:
/// the eaves and the walls round the rooms belong to the building).
fn building_covers(
	view: &dyn WorldView,
	building: BuildingId,
	x: i32,
	y: i32,
) -> bool {
	let bounds = view.building(building).bounds;
	let in_grown_bounds = (bounds.x - COLLAPSE_MARGIN..bounds.x2 + COLLAPSE_MARGIN).contains(&x)
		&& (bounds.y - COLLAPSE_MARGIN..bounds.y2 + COLLAPSE_MARGIN).contains(&y);
	in_grown_bounds || view.rooms_of_building(building).any(|room| room.holds(x, y))
}

/// C29: the level of the ground; below it nothing above the camera's level is drawn.
const GROUND_LEVEL: i32 = 0;

/// C7: how far round a collapsed building's bounds its squares reach.
const COLLAPSE_MARGIN: i32 = 1;
