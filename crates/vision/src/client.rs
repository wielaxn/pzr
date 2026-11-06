//! The client's (and single player's) vision for one frame: the could-see and can-see flags, the smoothed cone and the seen
//! memory, per local player (spec `spec/sim/vision.md` S1, `spec/render/vision.md` V5 to V20).
//!
//! Render only draws from the [`ViewFrame`] this returns; the cut-away flags and fog of war read the same field.

use std::collections::BTreeMap;

use pz_core::LocalPlayerId;
use pz_world::{SquareArea, WorldView};

use crate::block::SightBlock;
use crate::cone::{ConeState, ViewShape};
use crate::field::{SightField, could_see_field};
use crate::line::LineOptions;
use crate::memory::SeenMemory;
use crate::tunables::VisionTunables;
use crate::viewer::ViewerState;

/// Squares round the viewer that the client computes flags for: the oracle's listings cover 14 squares each way (29 by 29).
pub const DEFAULT_VIEW_RADIUS_SQUARES: i32 = 14;

/// The result of one update for one viewer.
#[derive(Debug, Clone)]
pub struct ViewFrame {
	/// The could-see and can-see flags of the viewer's level.
	pub field: SightField,
	/// The field of view this frame (smoothed cone value, circle radius, axis).
	pub shape: ViewShape,
}

/// The vision of all local players on this machine.
#[derive(Debug, Clone, Default)]
pub struct ClientVision {
	tunables: VisionTunables,
	cones: BTreeMap<LocalPlayerId, ConeState>,
	seen: SeenMemory,
}

impl ClientVision {
	/// Vision with the vanilla constants.
	pub fn new() -> ClientVision {
		ClientVision::default()
	}

	/// Vision with other constants (the parity harnesses always use the defaults).
	pub fn with_tunables(tunables: VisionTunables) -> ClientVision {
		ClientVision {
			tunables,
			..ClientVision::default()
		}
	}

	/// The constants in use.
	pub fn tunables(&self) -> &VisionTunables {
		&self.tunables
	}

	/// The seen memory of all players.
	pub fn seen(&self) -> &SeenMemory {
		&self.seen
	}

	/// The seen memory, for the save crate to take changes from and restore chunks into.
	pub fn seen_mut(&mut self) -> &mut SeenMemory {
		&mut self.seen
	}

	/// The smoothed cone state of a player (the start state before the first update).
	pub fn cone_of(&self, player: LocalPlayerId) -> ConeState {
		self.cones.get(&player).copied().unwrap_or_default()
	}

	/// Moves a player's cone to where it settles for the viewer's state, as if the player had stood a few hundred updates. For
	/// harnesses and tests; the game itself starts the cone at 0 (V17).
	pub fn settle_cone(&mut self, viewer: &ViewerState) {
		let cone = self.cones.entry(viewer.player).or_default();
		cone.settle(viewer, &self.tunables.cone);
	}

	/// One update for one viewer: moves the cone, works out the flags of the squares within `radius` of the viewer on its
	/// level, and adds what is can-see to the seen memory.
	pub fn update(
		&mut self,
		world: &dyn WorldView,
		viewer: &ViewerState,
		radius: i32,
	) -> ViewFrame {
		let cone = self.cones.entry(viewer.player).or_default();
		cone.update(viewer, &self.tunables.cone);
		let shape = ViewShape::of(viewer, cone, &self.tunables);
		let square = viewer.square();
		let area = SquareArea::around(square.x, square.y, radius);
		let field = if viewer.sees_everything {
			let mut everything = SightField::blind(area, square.z);
			everything.see_everything();
			everything
		} else {
			let block = SightBlock::read(world, area, square.z..=square.z);
			let mut field = could_see_field(&block, square, area, LineOptions::default());
			field.apply_view(viewer, &shape, &self.tunables.cone);
			field
		};
		self.seen.record(viewer.player, &field);
		ViewFrame { field, shape }
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::viewer::LookDirection;
	use pz_world::fake::{FlatObject, flat_catalog};
	use pz_world::{FlatWorld, SquarePos};

	fn field_world() -> FlatWorld {
		let mut world = FlatWorld::new(flat_catalog(&[("grass_0", &[], &[])]));
		for y in 0..30 {
			for x in 0..30 {
				world = world.with_square((x, y, 0), &[FlatObject::plain("grass_0")]);
			}
		}
		world
	}

	fn viewer(player: u8, x: i32, y: i32) -> ViewerState {
		let mut viewer = ViewerState::on_foot(LocalPlayerId(player), SquarePos::new(x, y, 0));
		viewer.look = LookDirection::EAST;
		viewer
	}

	#[test]
	fn v17_the_first_frame_has_the_narrowest_cone_and_a_settled_cone_sees_ahead() {
		let world = field_world();
		let mut vision = ClientVision::new();
		let me = viewer(0, 10, 15);
		let first = vision.update(&world, &me, 8);
		assert!(first.shape.cone_degrees < 10.0);
		assert!(
			!first.field.can_see(18, 15),
			"a cone of a few degrees does not reach the far square east"
		);
		vision.settle_cone(&me);
		let settled = vision.update(&world, &me, 8);
		assert!(settled.field.can_see(18, 15));
		assert!((settled.shape.cone_degrees - 144.0).abs() < 0.1);
	}

	#[test]
	fn v20_what_a_player_saw_stays_seen_after_the_player_turns_away() {
		let world = field_world();
		let mut vision = ClientVision::new();
		let mut me = viewer(0, 10, 15);
		vision.settle_cone(&me);
		vision.update(&world, &me, 8);
		let ahead = SquarePos::new(18, 15, 0);
		assert!(vision.seen().is_seen(me.player, ahead));
		me.look = LookDirection::WEST;
		let turned = vision.update(&world, &me, 8);
		assert!(!turned.field.can_see(18, 15));
		assert!(vision.seen().is_seen(me.player, ahead));
	}

	#[test]
	fn two_local_players_keep_their_own_cone_and_their_own_seen_squares() {
		let world = field_world();
		let mut vision = ClientVision::new();
		let first = viewer(0, 10, 15);
		let second = viewer(1, 20, 15);
		vision.settle_cone(&first);
		vision.update(&world, &first, 8);
		vision.update(&world, &second, 8);
		assert!(vision.cone_of(first.player).degrees() > 100.0);
		assert!(vision.cone_of(second.player).degrees() < 10.0);
		let near_second = SquarePos::new(22, 15, 0);
		assert!(vision.seen().is_seen(second.player, near_second));
		assert!(
			!vision
				.seen()
				.is_seen(first.player, SquarePos::new(28, 15, 0))
		);
	}

	#[test]
	fn v20_a_player_who_sees_everything_has_every_square_in_the_area_seen() {
		let world = field_world();
		let mut vision = ClientVision::new();
		let mut me = viewer(0, 10, 15);
		me.sees_everything = true;
		let frame = vision.update(&world, &me, 5);
		assert_eq!(frame.field.can_see_squares().count(), 11 * 11);
		assert!(vision.seen().is_seen(me.player, SquarePos::new(5, 10, 0)));
	}
}
