//! The `zombie` objects of a scene drawn as bodies (scene key `zombies`: `body`): each stands at its place inside its square, faces the viewer,
//! is dressed by the look file of its outfit and is in the first instant of the zombie idle clip. The looks are the files the client's
//! `zombie_look` test writes (`look_zombie_<outfit>.txt` and `.rgba`, with `PZR_LOOK_DUMP`) in the folder named by `PZR_LOOK_DIR`, or
//! `.local/renders/looks` of the repository.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use pz_render_shared::character_model::{
	BodyPlacement, BodyPose, BodySex, CharacterLook, clip_start_pose,
};
use pz_render_shared::ecs::resources::character_models::CharacterModels;
use pz_render_shared::ecs::systems::collect_character_models::ground_shadow;
use pz_render_shared::projection::Camera;
use pz_render_shared::scene::{SceneObjectKind, Shot};
use pz_render_shared::types::body_to_draw::BodyToDraw;
use pz_render_shared::types::posed_body::PosedBody;
use pz_render_shared::view::ViewDescription;

#[path = "../../tests/common/look_files.rs"]
mod look_files;

/// The clip whose first instant stands for the idle zombie.
const IDLE_CLIP: &str = "Zombie/Zombie_Idle";
/// The way a scene's zombies face: toward the viewer, an eighth of a turn from east toward south.
const FACING_THE_VIEWER: f32 = std::f32::consts::FRAC_PI_4;
/// The prefix of the look files of zombies.
const LOOK_PREFIX: &str = "zombie_";
/// The folder the looks are in when `PZR_LOOK_DIR` is not set, below the repository root.
const DEFAULT_LOOK_FOLDER: &str = ".local/renders/looks";
/// The light of the square the shadow is made for: the scenes' lighting is off, so the ground is fully lit.
const FULL_LIGHT: f32 = 1.0;

// pzr:dev D1506 a scene's zombie is a man of the look file of its outfit, facing the viewer in the first instant of the idle clip, where the stock's is random in look, facing and pose
/// The zombies' bodies of a run: the models read once, the pose of the idle clip and the looks found.
pub struct SceneZombies {
	models: CharacterModels,
	pose: BodyPose,
	looks: Vec<(String, CharacterLook)>,
}

impl SceneZombies {
	pub fn new(install: &Path) -> Result<SceneZombies, String> {
		let folder = std::env::var("PZR_LOOK_DIR")
			.map(PathBuf::from)
			.unwrap_or_else(|_| pz_core::local_config::repo_root().join(DEFAULT_LOOK_FOLDER));
		Ok(SceneZombies {
			models: CharacterModels::at(install.to_owned()),
			pose: clip_start_pose(install, IDLE_CLIP)?,
			looks: look_files::looks_of_folder(&folder),
		})
	}

	/// The bodies of the shot's `zombie` objects, posed and standing where the view puts them.
	pub fn bodies(
		&mut self,
		shot: &Shot,
		view: &ViewDescription,
	) -> Result<Vec<PosedBody>, String> {
		let area = view.picture_area();
		let camera = Camera {
			offset_x: area.left,
			offset_y: area.top,
			zoom: 1.0,
			width: area.width as u32,
			height: area.height as u32,
		};
		let mut bodies = Vec::new();
		for object in &shot.objects {
			let SceneObjectKind::Zombie {
				outfit,
				at,
			} = &object.kind
			else {
				continue;
			};
			let look = self.look_of(outfit)?;
			let loaded = self
				.models
				.dressed(BodySex::Male, &look)
				.ok_or_else(|| format!("the zombie body of {outfit} does not load"))?;
			let (x, y) = (f64::from(object.x) + at.0, f64::from(object.y) + at.1);
			let level = f64::from(object.z);
			let feet = camera.exact_position(x, y, level);
			let body = BodyToDraw {
				meshes: loaded.meshes,
				rest: loaded.rest,
				placement: BodyPlacement {
					feet_pixel: (feet.0.round() as f32, feet.1.round() as f32),
					feet_key: x + y + 2.0 * level,
					angle: FACING_THE_VIEWER,
					sex: BodySex::Male,
					origin: (area.left, area.top),
				},
				footprint: loaded.footprint,
				own_tile: (object.x, object.y, object.z),
				shadow: self
					.models
					.shadow_picture()
					.map(|texture| ground_shadow(texture, FULL_LIGHT, 0.0)),
			};
			bodies.push(PosedBody::of(&body, Some(&self.pose)));
		}
		Ok(bodies)
	}

	fn look_of(
		&self,
		outfit: &str,
	) -> Result<Arc<CharacterLook>, String> {
		let wanted = format!("{LOOK_PREFIX}{outfit}");
		self.looks
			.iter()
			.find(|(name, _)| *name == wanted)
			.map(|(_, look)| Arc::new(look.clone()))
			.ok_or_else(|| {
				format!(
					"no look file for the zombie outfit {outfit}: run the client test `zombie_look` with PZR_LOOK_DUMP set to the look folder"
				)
			})
	}
}
