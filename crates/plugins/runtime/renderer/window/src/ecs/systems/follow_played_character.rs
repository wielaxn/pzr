//! Update stage: the camera follows the played character where the picture of this frame draws it, between its last two updates.

use pz_camera::ecs::resources::follow::{CharacterFacts, FollowedCharacter};
use pz_entities::{Res, ResMut};

use crate::ecs::resources::played_place::PlayedCharacter;

pub fn follow_played_character(
	character: Res<PlayedCharacter>,
	mut followed: ResMut<FollowedCharacter>,
) {
	if let Some(place) = character.0 {
		followed.0 = Some(CharacterFacts::standing_at(place.shown()));
	}
}
