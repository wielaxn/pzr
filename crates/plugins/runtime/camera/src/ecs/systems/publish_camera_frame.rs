//! Update stage, last step of the stock camera's frame (O1): the five camera numbers and what follows from them are published for the
//! renderer, the picker, the Lua API and the audio parameter.

use pz_entities::{In, Res, ResMut};
use pz_render_shared::projection::FollowedPosition;

use crate::ecs::handoffs::{PanMoved, RecentredOffsets};
use crate::ecs::resources::follow::FollowedCharacter;
use crate::ecs::resources::frame::{CameraFrame, CameraMode};
use crate::ecs::resources::pan_memory::PanMemory;
use crate::logic::offsets::{snap_view_centre_to_offsets, view_centre_in_squares};
use crate::logic::zoom_state::ZoomState;

pub fn publish_camera_frame(
	recentred: In<RecentredOffsets>,
	pan: In<PanMoved>,
	character: Res<FollowedCharacter>,
	zoom: Res<ZoomState>,
	memory: Res<PanMemory>,
	mut frame: ResMut<CameraFrame>,
) {
	let Some(character) = character.0 else {
		return;
	};
	let recentred = recentred.value();
	let pan = *pan.value();
	// The view's centre is the character's place moved by the pan; the renderer centres the picture there and reads the character's own place for the rules that follow the player.
	let (x, y) = view_centre_in_squares((character.place.x, character.place.y), pan);
	// pzr:dev D061 the view centre handed to the renderer is moved by up to a unit and a half on the screen in the frames where the renderer's double-precision cut of the offsets would differ by one unit from the published single-precision offsets, so the picture is drawn at exactly the published offsets
	let (x, y) = snap_view_centre_to_offsets(
		(x, y),
		f64::from(recentred.camera_level),
		(recentred.viewport.width, recentred.viewport.height),
		f64::from(zoom.reported()),
		recentred.shown,
	);
	let (min_level, max_level) = if zoom.is_enabled() {
		(zoom.list().min(), zoom.list().max())
	} else {
		(1.0, 1.0)
	};
	*frame = CameraFrame {
		mode: CameraMode::Stock,
		offsets: recentred.shown,
		previous_offsets: frame.offsets,
		pan,
		zoom: zoom.reported(),
		shown_level: zoom.shown_level(),
		target_level: zoom.target(),
		min_level,
		max_level,
		camera_level: recentred.camera_level,
		viewport: recentred.viewport,
		offscreen: recentred.offscreen,
		view_centre: FollowedPosition {
			x,
			y,
			level: f64::from(recentred.camera_level),
		},
		changing: memory.state.is_off_centre() || zoom.is_moving(),
		audio_zoom: zoom.audio_parameter(),
	};
}
