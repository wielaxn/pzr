//! A viewer that looks as a player does: the look vector is the animated pose's and the flags are renewed by a timer from a view some updates old (spec V37, VS1).

use pz_entities::hecs::{Entity, World};

use crate::ecs::components::view_radius::ViewRadius;
use crate::ecs::components::viewer::{Viewer, viewer_parts};
use crate::logic::cone::{ConeState, ViewShape};
use crate::logic::field::SightField;
use crate::logic::look::{LookInputs, ViewHistory};
use crate::logic::refresh::FlagTimer;
use crate::logic::tunables::VisionTunables;
use crate::logic::viewer::ViewerState;

/// The components of a viewer that looks as a player does: those of [`spawn_viewer`](crate::ecs::components::viewer::spawn_viewer) and the
/// parts of the look: the look angle the owner of the character's animation writes before the Vision stage ([`LookInputs`]), the history the
/// flags are worked out from and the timer that renews them. A viewer without these keeps the look its state holds and flags of the same update. Insert them into the
/// character's own entity, or spawn them ([`spawn_looking_viewer`]).
pub type LookingViewerParts =
	(Viewer, ViewRadius, ConeState, ViewShape, SightField, LookInputs, ViewHistory, FlagTimer);

pub fn looking_viewer_parts(
	state: ViewerState,
	inputs: LookInputs,
	radius: ViewRadius,
	tunables: &VisionTunables,
) -> LookingViewerParts {
	let (viewer, radius, cone, shape, field) = viewer_parts(state, radius, tunables);
	(viewer, radius, cone, shape, field, inputs, ViewHistory::default(), FlagTimer::default())
}

/// Spawns a looking viewer as an entity of its own.
pub fn spawn_looking_viewer(
	world: &mut World,
	state: ViewerState,
	inputs: LookInputs,
	radius: ViewRadius,
	tunables: &VisionTunables,
) -> Entity {
	world.spawn(looking_viewer_parts(state, inputs, radius, tunables))
}
