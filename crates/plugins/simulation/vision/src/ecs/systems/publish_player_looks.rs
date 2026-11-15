//! The look of each player, handed to the renderer.

use pz_entities::{Query, ResMut};

use crate::ecs::components::viewer::Viewer;
use crate::ecs::resources::player_looks::{PlayerLook, PlayerLooks};
use crate::logic::refresh::FlagTimer;

/// Writes the unlagged look and the view the standing flags were worked out from, of every viewer that keeps a flag timer, to [`PlayerLooks`] (V37 f).
pub fn publish_player_looks(
	mut looks: ResMut<PlayerLooks>,
	mut viewers: Query<(&Viewer, &FlagTimer)>,
) {
	looks.clear();
	for (viewer, timer) in viewers.iter() {
		let Some(flagged) = timer.worked_from() else {
			continue;
		};
		looks.set(
			viewer.0.player,
			PlayerLook {
				position: viewer.0.position,
				look: viewer.0.look,
				flagged,
			},
		);
	}
}
