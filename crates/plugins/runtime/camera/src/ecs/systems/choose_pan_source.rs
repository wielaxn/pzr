//! Update stage, second step (O1): which input moves the pan this update (P1), and the target it asks for.

use pz_entities::{In, Out, Res};

use crate::ecs::handoffs::{ChosenPan, SampledInput};
use crate::ecs::resources::follow::{CameraWorld, FollowedCharacter};
use crate::ecs::resources::options::CameraOptions;
use crate::ecs::resources::pan_memory::PanMemory;
use crate::logic::pan_source::{PanFacts, PanSurroundings, choose_pan};
use crate::logic::view_geometry::{offscreen_size, player_viewport};
use crate::logic::zoom_state::ZoomState;

pub fn choose_pan_source(
	sampled: In<SampledInput>,
	character: Res<FollowedCharacter>,
	world: Res<CameraWorld>,
	options: Res<CameraOptions>,
	zoom: Res<ZoomState>,
	memory: Res<PanMemory>,
	mut chosen: Out<ChosenPan>,
) {
	let (Some(character), input) = (character.0, sampled.value()) else {
		return;
	};
	let viewport = player_viewport(world.player_index, world.player_count, input.window);
	let facts = PanFacts {
		is_first_player: world.player_index == 0,
		pan_while_driving: options.pan_while_driving,
		pan_while_aiming: options.pan_while_aiming,
		vehicle: character.vehicle.map(|vehicle| vehicle.pan),
		joypad: world.joypad,
		pan_key_held: input.pan_key_held,
		movement_blocked: character.movement_blocked,
		// pzr:dev D057 the aim input of the frame before counts as aiming until the player plugin reports the aiming state (the aim key or the right mouse button, with a character played); the stock pans by the aiming state of the frame before
		aiming: character.aiming || memory.previous_aim_input,
		game_paused: world.game_paused,
		dead: character.dead,
		mouse_over_inventory: world.mouse_over_inventory,
	};
	let reported = zoom.reported();
	let around = PanSurroundings {
		viewport,
		mouse: input.mouse,
		zoom: reported,
		offscreen: offscreen_size(viewport, reported),
		player_level: character.place.level as f32,
	};
	chosen.0 = Some(choose_pan(&facts, &around));
}
