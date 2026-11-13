//! A local player's view: the state the vision rules read, and the parts the systems fill in.

use pz_entities::hecs::{Entity, World};
use pz_world::SquareArea;

use crate::ecs::components::view_radius::ViewRadius;
use crate::logic::cone::{ConeState, ViewShape};
use crate::logic::field::SightField;
use crate::logic::tunables::VisionTunables;
use crate::logic::viewer::ViewerState;

/// The state of the player who looks: place, look direction, stats, traits, gear. Whoever owns the character (the host, the
/// character plugin, a script) writes it before the Vision stage; the vision systems only read it.
#[derive(Debug, Clone)]
pub struct Viewer(pub ViewerState);

/// The components of a viewer: its state, its radius, a cone at game start, the shape that cone gives, and a field in which no square is
/// seen. The systems of the Vision stage move the last three from the first.
pub type ViewerParts = (Viewer, ViewRadius, ConeState, ViewShape, SightField);

pub fn viewer_parts(
	state: ViewerState,
	radius: ViewRadius,
	tunables: &VisionTunables,
) -> ViewerParts {
	let cone = ConeState::at_start();
	let shape = ViewShape::of(&state, &cone, tunables);
	let square = state.square();
	let field = SightField::blind(SquareArea::around(square.x, square.y, radius.0), square.z);
	(Viewer(state), radius, cone, shape, field)
}

/// Spawns a viewer as an entity of its own.
pub fn spawn_viewer(
	world: &mut World,
	state: ViewerState,
	radius: ViewRadius,
	tunables: &VisionTunables,
) -> Entity {
	world.spawn(viewer_parts(state, radius, tunables))
}
