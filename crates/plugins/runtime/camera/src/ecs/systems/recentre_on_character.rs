//! Update stage (O1): the offsets are worked out from the followed character's place of this frame, the new zoom and the pan (F1, F4, F5, P2).

use pz_entities::{In, Out, Res};

use crate::ecs::handoffs::{PanMoved, Recentred, RecentredOffsets, SampledInput, ZoomMoved};
use crate::ecs::resources::follow::{CameraWorld, FollowedCharacter};
use crate::logic::offsets::{FollowedPlace, camera_level, centred_offsets, shown_offsets};
use crate::logic::view_geometry::{offscreen_size, player_viewport};

pub fn recentre_on_character(
	sampled: In<SampledInput>,
	pan: In<PanMoved>,
	zoom: In<ZoomMoved>,
	character: Res<FollowedCharacter>,
	world: Res<CameraWorld>,
	mut recentred: Out<RecentredOffsets>,
) {
	let Some(character) = character.0 else {
		return;
	};
	let viewport = player_viewport(world.player_index, world.player_count, sampled.value().window);
	let offscreen = offscreen_size(viewport, *zoom.value());
	let place = FollowedPlace {
		x: character.place.x as f32,
		y: character.place.y as f32,
		z: character.place.level as f32,
	};
	let level = camera_level(place, character.climbing, character.vehicle.map(|v| v.body_level));
	let centred = centred_offsets(place, level, character.render_offset, offscreen);
	recentred.0 = Some(Recentred {
		shown: shown_offsets(centred, *pan.value()),
		camera_level: level,
		offscreen,
		viewport,
	});
}
