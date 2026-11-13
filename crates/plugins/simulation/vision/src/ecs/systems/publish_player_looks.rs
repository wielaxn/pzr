//! The look of each player, handed to the renderer.

use pz_entities::{Query, Res, ResMut};

use crate::ecs::components::viewer::Viewer;
use crate::ecs::resources::player_looks::{PlayerLook, PlayerLooks};
use crate::logic::look::ViewHistory;
use crate::logic::tunables::VisionTunables;

/// Writes the unlagged look and the lagged view of every viewer that keeps a history to [`PlayerLooks`] (V37 f).
pub fn publish_player_looks(
	tunables: Res<VisionTunables>,
	mut looks: ResMut<PlayerLooks>,
	mut viewers: Query<(&Viewer, &ViewHistory)>,
) {
	looks.clear();
	for (viewer, history) in viewers.iter() {
		let Some(flagged) = history.lagged(&tunables.look) else {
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
