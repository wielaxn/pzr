//! What a view is asked to draw.

use std::path::Path;

use pz_world::SquareArea;

use crate::frame::{WorldRect, areas_to_load};
use crate::projection::{Camera, FollowedPosition};
use crate::scene::{DEBUG_NO_LIGHTING, Facing, SceneFile, Shot};

/// How the squares are lit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lighting {
	/// Every square is drawn lit (the stock screenshots of the controlled scenes have lighting off).
	Off,
	/// Squares outside the player's field of view are drawn black (spec `spec/render/lighting.md` Li3).
	FieldOfView,
}

impl Lighting {
	/// Whether the shot made for a description switches lighting off.
	pub(crate) fn is_off(self) -> bool {
		self == Lighting::Off
	}
}

/// One picture of the world for one local player.
///
/// The cut-away walls and the field of view are worked out for the player standing where the camera looks. With split screen
/// each local player has a description of its own, with its own `player`, camera and target size.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ViewDescription {
	/// Which local player the picture is for (0 for the only player).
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
}

impl ViewDescription {
	/// The projection camera of the description.
	pub fn projection_camera(&self) -> Camera {
		Camera::following(
			self.camera,
			self.zoom,
			self.target_size.0,
			self.target_size.1,
		)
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

	/// The parts of the world a picture of `area` of the world (a rectangle at least as large as the window's picture) reads, as the player
	/// of this description sees it. Like [`ViewDescription::areas_needed`], one area per chunk, in the one order chunks are made in.
	pub fn areas_needed_for(&self, area: WorldRect) -> Vec<SquareArea> {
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
	pub fn from_scene_file(path: &Path, shot_name: Option<&str>) -> Result<ViewStart, String> {
		let scene = SceneFile::from_path(path).map_err(|e| e.to_string())?;
		let shots = scene.shots();
		let names: Vec<String> = shots.iter().map(|s| s.shot_name.clone()).collect();
		let shot = match shot_name {
			None => shots.into_iter().next().ok_or("the scene has no shots")?,
			Some(wanted) => shots
				.into_iter()
				.find(|s| s.shot_name == wanted)
				.ok_or_else(|| {
					format!(
						"the scene has no shot {wanted:?} (shots: {})",
						names.join(", ")
					)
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
		}
	}

	#[test]
	fn the_areas_of_the_pictures_own_rectangle_are_the_areas_the_view_needs() {
		for zoom in [0.25, 0.75, 1.0, 1.5, 2.5] {
			let view = description(zoom);
			assert_eq!(
				view.areas_needed_for(view.picture_area()),
				view.areas_needed()
			);
		}
	}
}
