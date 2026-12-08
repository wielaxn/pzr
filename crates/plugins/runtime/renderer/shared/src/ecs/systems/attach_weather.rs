//! Canvas: the weather of the shot goes with the frame the draws made (`spec/render/weather-draw.md`).

use std::sync::Arc;

use pz_entities::{In, Res};
use pz_world::{BuildingId, SquarePos, WorldView};

use crate::ecs::handoffs::DrawnFrame;
use crate::ecs::resources::context::RenderContext;
use crate::ecs::resources::request::RenderRequest;
use crate::ecs::resources::snapshot::Snapshot;
use crate::projection::Camera;
use crate::scene::Shot;
use crate::weather::{
	FOG_LEVELS, FogQuality, PrecipitationDrawing, WeatherOptions, WorldFacts, building_mask,
	channels_of_shot,
	drawn_fog_of, facts_frame, fog_rects, weather_frame_of_shot,
};

/// The frame carries the weather when the shot sets any and the install has the weather pictures.
pub fn attach_weather(
	drawn: In<DrawnFrame>,
	request: Res<RenderRequest>,
	context: Res<RenderContext>,
	snapshot: Res<Snapshot>,
) {
	if !drawn.is_made() {
		return;
	}
	let mut frame = drawn.take();
	let request = request.current();
	if let Some(textures) = context.weather_textures() {
		let camera = request.camera.world_picture();
		let options = request.shot.live_weather.unwrap_or(WeatherOptions::DEFAULT);
		let world = snapshot
			.handle()
			.read()
			.expect("the host does not change the world while a picture is made");
		let building = players_building(&*world, &request.shot);
		let live = request.shot.live_weather.is_some();
		let facts = WorldFacts {
			fog_rects: fog_of_frame(&*world, &request.shot, &options, &camera, frame.smallest_key),
			mask: building.filter(|_| options.precipitation == PrecipitationDrawing::Masked).map(
				|building| Arc::new(mask_of_building(&*world, &request.shot, &camera, building)),
			),
			..WorldFacts::default()
		};
		let offset = (camera.offset_x as f32, camera.offset_y as f32);
		let picture = (frame.width, frame.height);
		frame.weather = if live {
			Some(facts_frame(&request.shot, picture, offset, textures, facts, building.is_some()))
		} else {
			weather_frame_of_shot(
				&request.shot,
				picture,
				offset,
				textures,
				facts,
				building.is_some(),
			)
		}
		.map(Arc::new);
	}
	drawn.put(frame);
}

/// The building the player stands in, when he does.
fn players_building(
	world: &dyn WorldView,
	shot: &Shot,
) -> Option<BuildingId> {
	world.building_at(SquarePos::new(shot.settings.x, shot.settings.y, shot.settings.z))
}

/// The fog's rectangles, when the shot has fog and the quality draws rows: the squares without a room, read from the world.
fn fog_of_frame(
	world: &dyn WorldView,
	shot: &Shot,
	options: &WeatherOptions,
	camera: &Camera,
	smallest_key: i32,
) -> Vec<crate::weather::FogRect> {
	// a played game's canvas holds the rows whatever the fog is now: the fog comes and goes without the canvas being drawn again
	let weather_is_clear = shot.live_weather.is_none()
		&& drawn_fog_of(&channels_of_shot(shot), options) <= 0.0;
	if options.fog_quality == FogQuality::Ellipse || weather_is_clear {
		return Vec::new();
	}
	let outdoors = |x: i32, y: i32, z: i32| world.room_at(SquarePos::new(x, y, z)).is_none();
	fog_rects(camera, smallest_key, options.fog_quality, fog_levels(shot.settings.z), &outdoors)
}

/// The levels the fog's rows are made for: the ground, and the level above it only for a player who is not on the ground.
// pzr:dev D1575 the level above the ground gets fog rows only when the player is above the ground, where the stock's pictures with the player on the ground show no fog over the black of a building (FOG-SHADOW-LOOK)
fn fog_levels(player_level: i32) -> &'static [i32] {
	if player_level > 0 {
		&FOG_LEVELS
	} else {
		&FOG_LEVELS[..1]
	}
}

fn mask_of_building(
	world: &dyn WorldView,
	shot: &Shot,
	camera: &Camera,
	building: BuildingId,
) -> crate::weather::WeatherMask {
	let in_building =
		|x: i32, y: i32, z: i32| world.building_at(SquarePos::new(x, y, z)) == Some(building);
	building_mask(camera, shot.settings.z, &in_building)
}

#[cfg(test)]
mod tests {
	use super::*;

	// ledger: render.weather.fog.rooms.001
	// ledger: render.visibility.black.fog.001
	#[test]
	fn a_player_on_the_ground_gets_no_fog_rows_over_the_level_above_and_a_player_above_the_ground_gets_both() {
		assert_eq!(fog_levels(0), &[0]);
		assert_eq!(fog_levels(1), &[0, 1]);
		assert_eq!(fog_levels(2), &[0, 1]);
	}
}
