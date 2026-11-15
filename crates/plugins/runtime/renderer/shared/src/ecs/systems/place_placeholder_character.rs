//! Plan: the placeholder character's sprite, when the picture draws one.

use pz_entities::{In, Out, Res};

use crate::character::placeholder_sprite;
use crate::ecs::handoffs::{CharacterBodies, PlaceholderCharacter, Setup};
use crate::ecs::resources::character_models::CharacterModels;
use crate::ecs::resources::context::RenderContext;
use crate::ecs::resources::placeholder_pictures::PlaceholderPictures;
use crate::ecs::resources::request::RenderRequest;
use crate::scene::PlayerMode;

/// A capsule with a facing mark stands at the played character's feet when the rule is on and the view follows a played character.
/// Nothing is made otherwise: the picture is then exactly the one without the rule (the parity harnesses force the rule off).
pub fn place_placeholder_character(
	request: Res<RenderRequest>,
	context: Res<RenderContext>,
	pictures: Res<PlaceholderPictures>,
	setup: In<Setup>,
	bodies: In<CharacterBodies>,
	models: Res<CharacterModels>,
	mut sprite: Out<PlaceholderCharacter>,
) {
	if !context.rules.placeholder_character {
		return;
	}
	// the 3D body stands in for the capsule when the picture draws one, or when the host draws it over the picture
	if !bodies.0.is_empty() || models.template.is_some() {
		return;
	}
	if request.current().shot.settings.player != PlayerMode::Placeholder {
		return;
	}
	let view = &setup.value().viewpoint;
	// pzr:dev D094 the played character is a plain capsule with a facing mark, where the stock draws its animated 3D model
	sprite.0 = Some(placeholder_sprite(
		(view.x, view.y, view.level),
		setup.value().character_height,
		view.facing,
		&setup.value().world_camera,
		&pictures,
	));
}
