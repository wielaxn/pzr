//! A shot whose scene draws the played character (scene key `character`: `body` or `capsule`): drawn through the client's canvas path (the world pass
//! with the 3D pass between the sprites), with the scene's objects and tiles in the picture. The shots of such a scene with the player hidden take the same
//! path, so that a frame with the character and one without differ by the character alone.

use std::sync::{Arc, RwLock};

use pz_render_shared::ecs::SharedWorld;
use pz_render_shared::gpu::GpuContext;
use pz_render_shared::output::Picture;
use pz_render_shared::projection::FollowedPosition;
use pz_render_shared::scene::{CharacterDrawing, Shot};
use pz_render_shared::view::{FrameMaker, Lighting, ViewDescription};
use pz_render_shared::world::{WorldLoad, WorldMap};
use pz_render_vanilla::create_frame_maker;

use crate::options::Options;

/// The canvas-path renderer of the run, made when the first shot of a character scene needs it.
pub struct CharacterRig {
	context: GpuContext,
	maker: FrameMaker,
}

impl CharacterRig {
	pub fn new(
		context: &GpuContext,
		options: &Options,
	) -> CharacterRig {
		let mut maker = create_frame_maker(&options.install);
		maker.give_gpu(context.clone(), None);
		CharacterRig {
			context: context.clone(),
			maker,
		}
	}

	/// The picture of the shot: the world picture of the window, the character in it when the player is visible.
	pub fn picture(
		&mut self,
		shot: &Shot,
		drawing: CharacterDrawing,
		options: &Options,
		map: &Arc<RwLock<WorldMap>>,
	) -> Result<Picture, String> {
		let mut rules = options.rules;
		rules.character_model_3d = drawing == CharacterDrawing::Body;
		rules.placeholder_character = drawing == CharacterDrawing::Capsule;
		self.maker.set_rules(rules);
		self.maker.set_scene_of_views(Some(shot));
		let (x, y) = shot.settings.player_position();
		let place = FollowedPosition {
			x,
			y,
			level: f64::from(shot.settings.z),
		};
		let view = ViewDescription {
			player: 0,
			camera: place,
			facing: shot.settings.facing,
			zoom: shot.settings.zoom,
			target_size: options.size,
			lighting: Lighting::Off,
			character_place: shot.character_is_shown().then_some(place),
			pose_serial: 0,
		};
		for chunk in view.areas_needed() {
			map.write().expect("nothing else holds the world").ensure_area(chunk);
		}
		let world: SharedWorld = map.clone();
		let (exact, _) = self.maker.check_canvas(&view, &world).map_err(|e| e.to_string())?;
		let painted = self
			.maker
			.paint_canvas(&view, exact.window, &world, &exact)
			.map_err(|e| e.to_string())?
			.ok_or("the canvas does not stand in for the picture")?;
		if !painted.stats.missing_sprites.is_empty() {
			eprintln!(
				"{}: sprites the canvas could not find: {:?}",
				shot.shot_name, painted.stats.missing_sprites
			);
		}
		let side = |length: u32| (f64::from(length) * shot.settings.zoom) as u32;
		self.context
			.read_texture_rgba(
				&painted.canvas.texture,
				(side(options.size.0), side(options.size.1)),
			)
			.map_err(|e| e.to_string())
	}
}
