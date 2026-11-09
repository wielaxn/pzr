//! Made by `fire_node_events`: the animation events of this tick, for the plugins that react to them.

use pz_entities::Handoff;

use crate::types::AnimationEvent;

/// The events the animation nodes fired in this tick (footsteps, attack frames, sounds). The audio and combat plugins read them in the
/// stages after the Animation stage; none survives the tick.
#[derive(Debug, Default)]
pub struct FiredEvents(pub Vec<AnimationEvent>);

impl Handoff for FiredEvents {
	fn clear(&mut self) {
		self.0.clear();
	}

	fn is_empty(&self) -> bool {
		self.0.is_empty()
	}
}
