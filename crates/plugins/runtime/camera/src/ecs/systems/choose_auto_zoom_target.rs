//! Update stage (O1): with the automatic zoom on, the target is chosen from where the player is and what the pan is (Z4).

use pz_entities::{In, Res, ResMut};

use crate::ecs::handoffs::PanMoved;
use crate::ecs::resources::follow::FollowedCharacter;
use crate::logic::auto_zoom::{AutoZoomFacts, automatic_target};
use crate::logic::zoom_state::ZoomState;

pub fn choose_auto_zoom_target(
	pan: In<PanMoved>,
	character: Res<FollowedCharacter>,
	mut zoom: ResMut<ZoomState>,
) {
	let Some(character) = character.0 else {
		return;
	};
	if !zoom.is_automatic() {
		return;
	}
	let facts = AutoZoomFacts {
		indoors: character.indoors,
		hunting_zombie_near: character.hunting_zombie_near,
		targeted_recently: character.targeted_recently,
		running_or_sprinting: character.running_or_sprinting,
		in_vehicle: character.vehicle.is_some(),
		pan: *pan.value(),
	};
	let target = automatic_target(&facts, zoom.list());
	zoom.set_target_from_automatic(target);
}
