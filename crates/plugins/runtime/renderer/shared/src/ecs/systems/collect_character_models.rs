//! Plan: the 3D body of the played character, when the picture draws one.

use pz_entities::{In, Out, Res, ResMut};

use crate::character_model::BodyPlacement;
use crate::ecs::handoffs::{CharacterBodies, Setup};
use crate::ecs::resources::character_models::CharacterModels;
use crate::ecs::resources::context::RenderContext;
use crate::ecs::resources::played_body::PlayedBody;
use crate::ecs::resources::request::RenderRequest;
use crate::scene::{Facing, PlayerMode};
use crate::types::body_to_draw::BodyToDraw;

/// The stock body stands at the played character's feet when the rule is on, the view follows a played character and the install has the model.
/// Nothing is made otherwise, so the capsule (or nothing) is drawn exactly as before: the parity harnesses force the rule off.
pub fn collect_character_models(
	request: Res<RenderRequest>,
	context: Res<RenderContext>,
	played: Res<PlayedBody>,
	mut models: ResMut<CharacterModels>,
	setup: In<Setup>,
	mut bodies: Out<CharacterBodies>,
) {
	models.template = None;
	if !context.rules.character_model_3d {
		return;
	}
	if request.current().shot.settings.player != PlayerMode::Placeholder {
		return;
	}
	// pzr:dev D100 the played character is fully lit, with no shadow or fade, where the stock lights it by the square and its lamps
	let loaded = match &played.look {
		Some(look) => models.dressed(played.sex, look),
		None => models.body(played.sex),
	};
	let Some(loaded) = loaded else {
		return;
	};
	let setup = setup.value();
	let view = &setup.viewpoint;
	let level = f64::from(view.level);
	// the feet are at the character's height above its level (a stairs, a fall)
	// pzr:dev D500 the character's depth against the world is that of its height above the level (a stairs, a fall), not of the whole level; no stock picture decides the rule
	let height = level + setup.character_height;
	let feet = setup.world_camera.exact_position(view.x, view.y, height);
	// the feet are whole pixels, as the sprites of the world are
	let placement = BodyPlacement {
		feet_pixel: (feet.0.round() as f32, feet.1.round() as f32),
		feet_key: view.x + view.y + 2.0 * height,
		angle: played.angle.unwrap_or_else(|| angle_of(view.facing)),
		sex: played.sex,
		origin: (setup.world_camera.offset_x, setup.world_camera.offset_y),
	};
	let body = BodyToDraw {
		meshes: loaded.meshes,
		rest: loaded.rest,
		placement,
		footprint: loaded.footprint,
		own_tile: (view.x.floor() as i32, view.y.floor() as i32, view.level),
	};
	models.template = Some(body.clone());
	// pzr:dev D221 with the body left to the window the canvas holds none; the window draws it over the canvas at each pass's place
	if !models.left_to_the_host {
		bodies.0.push(body);
	}
}

/// The body angle of an eight-way facing: east is 0 and south a quarter turn.
pub fn angle_of(facing: Facing) -> f32 {
	let (east, south) = facing.direction();
	south.atan2(east) as f32
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn the_eight_facings_are_eighths_of_a_turn_from_east_towards_south() {
		let eighth = std::f32::consts::FRAC_PI_4;
		assert!((angle_of(Facing::East)).abs() < 1e-6);
		assert!((angle_of(Facing::SouthEast) - eighth).abs() < 1e-6);
		assert!((angle_of(Facing::South) - 2.0 * eighth).abs() < 1e-6);
		assert!((angle_of(Facing::North) + 2.0 * eighth).abs() < 1e-6);
		assert!((angle_of(Facing::West).abs() - 4.0 * eighth).abs() < 1e-6);
	}
}
