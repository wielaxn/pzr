//! Made by `advance_tracks`: what every track did in this update.

use pz_entities::Handoff;
use pz_entities::hecs::Entity;

use crate::types::TrackStep;

/// The steps of the tracks of one actor in this update.
#[derive(Debug, Clone, PartialEq)]
pub struct ActorTrackSteps {
	pub actor: Entity,
	pub steps: Vec<TrackStep>,
}

/// Made by `advance_tracks`, read by `fire_node_events` and `extract_root_motion`; none survives the tick.
#[derive(Debug, Default)]
pub struct TrackSteps(pub Vec<ActorTrackSteps>);

impl Handoff for TrackSteps {
	fn clear(&mut self) {
		self.0.clear();
	}

	fn is_empty(&self) -> bool {
		self.0.is_empty()
	}
}
