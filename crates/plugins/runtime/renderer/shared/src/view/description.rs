//! What a view is asked to draw.

use std::path::Path;

use pz_world::SquareArea;

use crate::frame::{WorldRect, areas_to_load};
use crate::projection::{Camera, FollowedPosition};
use crate::scene::{DEBUG_NO_LIGHTING, Facing, SceneFile, Shot};
use crate::types::flagged_view::FlaggedView;

/// The stock places the square-pixel pictures 0.44 zoom-1 pixel lower than the whole-pixel place, and no sideways (edges-and-shadows.md E3, the
/// oracle's constant); it is below half a pixel at zoom 1, where it cannot be seen, and a window pixel or more zoomed in. fitted: the amount grows with
/// the magnification (two window pixels at 0.25, one at 0.5 against the stock frames of run `still-alias-3`; held out: none yet).
const CHUNK_PICTURE_SITS_LOWER_PIXELS: f64 = 0.44;

/// How close to a whole number the magnification of a zoomed-in picture has to be to count as whole.
const WHOLE_MAGNIFICATION_SLACK: f64 = 1e-6;

/// How the squares are lit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lighting {
	/// Every square is drawn lit (the stock screenshots of the controlled scenes have lighting off).
	Off,
	/// The world is lit as the stock lights it: the squares the player has not seen are black, the ones he has seen carry the sky light and
	/// the light that flows into buildings from it (`spec/render/lighting.md` Li3, `lighting-grid.md`, `vision-darkening.md`).
	FieldOfView,
}

impl Lighting {
	/// Whether the shot made for a description switches lighting off.
	pub fn is_off(self) -> bool {
		self == Lighting::Off
	}
}

/// The `player` of a view with no character at all: a free camera over the world, nobody stands where it looks.
pub const NO_CHARACTER: u8 = u8::MAX;

/// One picture of the world for one local player.
///
/// The cut-away walls and the field of view are worked out for the player standing where the camera looks. With split screen
/// each local player has a description of its own, with its own `player`, camera and target size.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ViewDescription {
	/// Which local player the picture is for (0 for the only player), or [`NO_CHARACTER`] for a free camera.
	pub player: u8,
	/// Where the camera looks: x and y in squares, and the level.
	pub camera: FollowedPosition,
	/// The direction the player faces (the cone of the field of view).
	pub facing: Facing,
	/// The zoom factor; a larger factor shows more of the world.
	pub zoom: f64,
	/// The size of the target in pixels.
	pub target_size: (u32, u32),
	pub lighting: Lighting,
	/// Where the played character stands, when the picture may draw it (the placeholder capsule, when the render rule for it is on): the
	/// level is its own. The cut-away walls, the field of view, the tree fade and the character read this place; the projection reads
	/// `camera`, which an aim pan moves away from the character. `None`: no character is drawn, and the player (for the rules that read
	/// one) stands where the camera looks. Only a window that plays a game sets it.
	pub character_place: Option<FollowedPosition>,
	/// Counts the changes of the played body's pose and facing (the window keeps it); a picture of the same camera is drawn again when it differs.
	pub pose_serial: u64,
	/// The view the played character's could-see and can-see flags were last worked out from (the renewal of about 90 ms before). The lit squares, the
	/// seen memory and the cut-aways read the flags of it and not of the place and facing above; `None`: those (a scene, a free camera, a game without
	/// the vision rules).
	pub flagged: Option<FlaggedView>,
}

impl ViewDescription {
	/// Whether a character of a local player stands where the camera looks (false for a free camera).
	pub fn has_character(&self) -> bool {
		self.player != NO_CHARACTER
	}

	/// The projection camera of the description.
	pub fn projection_camera(&self) -> Camera {
		Camera::following(self.camera, self.zoom, self.target_size.0, self.target_size.1)
	}

	/// Where the view's world picture lies in the world, in zoom-1 pixels (the window's size times the zoom).
	pub fn picture_area(&self) -> WorldRect {
		let camera = self.projection_camera().world_picture();
		WorldRect {
			left: camera.offset_x,
			top: camera.offset_y,
			width: i64::from(camera.width),
			height: i64::from(camera.height),
		}
	}

	/// Zoomed in by a whole number the stock puts its square-pixel pictures at the exact camera, to the window's pixel: the window pixels the
	/// picture sits right of the whole zoom-1 pixel of [`ViewDescription::picture_area`] (left of it when negative). Zero at every other zoom.
	pub fn picture_phase(&self) -> (i32, i32) {
		let magnification = 1.0 / self.zoom;
		let whole_magnification = self.zoom < 1.0 && (magnification - magnification.round()).abs() < WHOLE_MAGNIFICATION_SLACK;
		if !whole_magnification {
			return (0, 0);
		}
		let (x, y) =
			Camera::following_remainder(self.camera, self.zoom, self.target_size.0, self.target_size.1);
		// a half pixel goes down: fitted against the stock frames of run `still-alias-3` (0.5 and 1.5 at zoom 0.5)
		let phase_of = |remainder: f64, lower_by: f64| (((remainder - lower_by) * magnification) - 0.5).ceil() as i32;
		(phase_of(x, 0.0), phase_of(y, CHUNK_PICTURE_SITS_LOWER_PIXELS))
	}

	/// Where the exact camera lies against the picture's whole-pixel corner, in picture pixels, with the picture's lowering (the place the stock draws its square-pixel
	/// pictures at, `picture_phase`) taken off the vertical: a body drawn at the window's resolution stands at its exact feet position less this.
	pub fn body_camera_remainder(&self) -> (f64, f64) {
		let (x, y) = Camera::following_remainder(self.camera, self.zoom, self.target_size.0, self.target_size.1);
		(x, y - CHUNK_PICTURE_SITS_LOWER_PIXELS)
	}

	/// The parts of the world a picture of `area` of the world (a rectangle at least as large as the window's picture) reads, as the player
	/// of this description sees it. Like [`ViewDescription::areas_needed`], one area per chunk, in the one order chunks are made in.
	pub fn areas_needed_for(
		&self,
		area: WorldRect,
	) -> Vec<SquareArea> {
		areas_to_load(&Shot::for_view(self), &area_camera(&area))
	}

	/// The parts of the world the picture reads, one area per chunk in the one order chunks are made in. The program that owns the
	/// world loads them (`WorldLoad::ensure_area`) before the view draws.
	pub fn areas_needed(&self) -> Vec<SquareArea> {
		areas_to_load(&Shot::for_view(self), &self.projection_camera())
	}
}

/// The camera of a picture of a rectangle of the world at zoom 1.
pub(super) fn area_camera(area: &WorldRect) -> Camera {
	Camera {
		offset_x: area.left,
		offset_y: area.top,
		zoom: 1.0,
		width: area.width as u32,
		height: area.height as u32,
	}
}

/// Where a program starts looking: the camera of a scene file's shot. For a client that opens on the place a scene names.
#[derive(Debug, Clone, PartialEq)]
pub struct ViewStart {
	pub shot_name: String,
	pub camera: FollowedPosition,
	pub facing: Facing,
	pub zoom: f64,
	pub lighting: Lighting,
}

impl ViewStart {
	/// The camera of the named shot of a scene file, or of its first shot.
	pub fn from_scene_file(
		path: &Path,
		shot_name: Option<&str>,
	) -> Result<ViewStart, String> {
		let scene = SceneFile::from_path(path).map_err(|e| e.to_string())?;
		let shots = scene.shots();
		let names: Vec<String> = shots.iter().map(|s| s.shot_name.clone()).collect();
		let shot = match shot_name {
			None => shots.into_iter().next().ok_or("the scene has no shots")?,
			Some(wanted) => shots.into_iter().find(|s| s.shot_name == wanted).ok_or_else(|| {
				format!("the scene has no shot {wanted:?} (shots: {})", names.join(", "))
			})?,
		};
		let (x, y) = shot.settings.player_position();
		Ok(ViewStart {
			camera: FollowedPosition {
				x,
				y,
				level: f64::from(shot.settings.z),
			},
			facing: shot.settings.facing,
			zoom: shot.settings.zoom,
			lighting: if shot.debug_options.get(DEBUG_NO_LIGHTING) == Some(&true) {
				Lighting::Off
			} else {
				Lighting::FieldOfView
			},
			shot_name: shot.shot_name,
		})
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	fn description(zoom: f64) -> ViewDescription {
		ViewDescription {
			player: 0,
			camera: FollowedPosition {
				x: 10693.7,
				y: 9372.7,
				level: 0.0,
			},
			facing: Facing::South,
			zoom,
			target_size: (1280, 720),
			lighting: Lighting::Off,
			character_place: None,
			pose_serial: 0,
			flagged: None,
		}
	}

	/// A description of a camera standing `across` tiles east of the middle of the square (10698, 9361), in a window of 1280 by 720.
	fn east_of_the_middle(
		zoom: f64,
		across: f64,
	) -> ViewDescription {
		ViewDescription {
			camera: FollowedPosition {
				x: 10698.5 + across,
				y: 9361.5,
				level: 0.0,
			},
			..description(zoom)
		}
	}

	/// The stock's frames of run `still-alias-3` at zoom 0.25: a step of 1/256 tile east moves the whole picture by one window pixel, and the
	/// picture stands two window pixels lower than the whole-pixel place at the middle of the square.
	#[test]
	fn zoomed_in_by_four_the_picture_follows_the_camera_to_the_window_pixel() {
		let phases: Vec<(i32, i32)> = (0..5)
			.map(|step| east_of_the_middle(0.25, f64::from(step) / 256.0).picture_phase())
			.collect();
		assert_eq!(phases, vec![(0, -2), (1, -1), (2, -1), (3, 0), (0, 0)]);
	}

	#[test]
	fn the_picture_stays_on_whole_pixels_at_zoom_one_and_at_zooms_that_are_not_whole() {
		for zoom in [1.0, 0.75, 1.5, 2.5] {
			assert_eq!(east_of_the_middle(zoom, 3.0 / 256.0).picture_phase(), (0, 0), "zoom {zoom}");
		}
	}

	#[test]
	fn the_areas_of_the_pictures_own_rectangle_are_the_areas_the_view_needs() {
		for zoom in [0.25, 0.75, 1.0, 1.5, 2.5] {
			let view = description(zoom);
			assert_eq!(view.areas_needed_for(view.picture_area()), view.areas_needed());
		}
	}
}
