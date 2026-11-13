//! Plan: the vision polygon of the picture (`spec/render/vision-darkening.md` VD7).

use pz_entities::{In, Out, Res, ResMut};

use crate::ecs::handoffs::{Setup, VisionShadowMade};
use crate::ecs::resources::phase_times::PhaseTimes;
use crate::ecs::resources::player_light::PlayerLight;
use crate::ecs::resources::read_casters::ReadCasters;
use crate::ecs::resources::request::RenderRequest;
use crate::lighting::vision_shadow::{Looker, PolygonPicture, cast_polygon};
use crate::types::picture_request::PictureKind;

/// The shadow cast from the player's exact position behind the walls and solid squares of his level and outside his cone, as a coverage mask over the
/// picture. Only a picture that is a whole picture (a frame) carries it: the canvases of a host that moves its window over them hold no polygon, and
/// the host casts it again for the camera of each pass (`cast::polygon_for_view`). A free camera has no player to cast it, and a scene can switch it off.
pub fn cast_vision_shadow(
	setup: In<Setup>,
	read: Res<ReadCasters>,
	request: Res<RenderRequest>,
	light: Res<PlayerLight>,
	mut times: ResMut<PhaseTimes>,
	mut made: Out<VisionShadowMade>,
) {
	let request = request.current();
	let setup = setup.value();
	let is_a_whole_picture = matches!(request.kind, PictureKind::Frame);
	let Some(read) = read.0.as_ref().filter(|_| is_a_whole_picture && setup.has_character) else {
		return;
	};
	// pzr:dev D191 no full-screen shadow for a sight-blocking tree on the player's square and no skipping of walls at the edge of the loaded area
	let looker = Looker {
		position: (setup.player.x, setup.player.y),
		level: setup.player.level,
		look: setup.player.facing.direction(),
	};
	let picture = PolygonPicture {
		camera: &setup.world_camera,
		window: setup.window,
		zoom: f64::from(setup.zoom),
		view_cone_opacity: light.view_cone_opacity,
	};
	let shadow = cast_polygon(&looker, &read.casters, &picture);
	made.0 = Some(shadow.shared());
	times.0.lap("vision shadow");
}
