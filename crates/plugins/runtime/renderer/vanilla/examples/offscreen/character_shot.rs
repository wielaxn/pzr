//! A shot whose scene draws the played character (scene key `character`: `body` or `capsule`): drawn through the client's canvas path (the world pass
//! with the 3D pass between the sprites), with the scene's objects and tiles in the picture. The shots of such a scene with the player hidden take the same
//! path, so that a frame with the character and one without differ by the character alone.

use std::sync::{Arc, RwLock};

use pz_render_shared::ecs::SharedWorld;
use pz_render_shared::ecs::resources::gpu::Show;
use pz_render_shared::gpu::GpuContext;
use pz_render_shared::output::Picture;
use pz_render_shared::projection::FollowedPosition;
use pz_render_shared::scene::{CharacterDrawing, Shot};
use pz_render_shared::types::canvas::Canvas;
use pz_render_shared::types::posed_body::PosedBody;
use pz_render_shared::view::{CANVAS_FORMAT, FrameMaker, Lighting, ViewDescription, WorldPainter};
use pz_render_shared::world::{WorldLoad, WorldMap};
use pz_render_vanilla::{create_frame_maker, create_painter};

use crate::options::Options;
use crate::zombie_bodies::SceneZombies;

/// The canvas-path renderer of the run, made when the first shot of a character scene needs it.
pub struct CharacterRig {
	context: GpuContext,
	maker: FrameMaker,
	/// Shows the part of a canvas through the window's pass, with the bodies laid over it.
	painter: Arc<dyn WorldPainter>,
	/// The bodies of the scenes' zombies, made when the first scene that draws them is shot.
	zombies: Option<SceneZombies>,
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
			painter: create_painter(context),
			zombies: None,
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
		self.maker.leave_body_to_the_host(options.body_over_canvas);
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
			flagged: None,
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
		let picture = (side(options.size.0), side(options.size.1));
		let zombies = if shot.zombies_drawn() {
			let scene_zombies = match &mut self.zombies {
				Some(made) => made,
				none => none.insert(SceneZombies::new(&options.install)?),
			};
			scene_zombies.bodies(shot, &view)?
		} else {
			Vec::new()
		};
		if options.through_window_pass || options.body_over_canvas || !zombies.is_empty() {
			return self.shown_by_window_pass(&painted.canvas, picture, options, zombies);
		}
		self.context.read_texture_rgba(&painted.canvas.texture, picture).map_err(|e| e.to_string())
	}

	/// The picture the window's pass makes from the canvas: the body the canvas left out (none, unless `--body-over-canvas`) and the scene's
	/// zombies are drawn over the part, hidden by the sprites of the canvas that are nearer (the whole canvas is the part, at the place the canvas
	/// was made for).
	fn shown_by_window_pass(
		&self,
		canvas: &Canvas,
		picture: (u32, u32),
		options: &Options,
		zombies: Vec<PosedBody>,
	) -> Result<Picture, String> {
		let mut bodies: Vec<PosedBody> = self
			.maker
			.body_template()
			.filter(|_| options.body_over_canvas)
			.iter()
			.map(|template| PosedBody::of(template, None))
			.collect();
		bodies.extend(zombies);
		let target = self.context.device.create_texture(&wgpu::TextureDescriptor {
			label: Some("window picture of the shot"),
			size: wgpu::Extent3d {
				width: options.size.0,
				height: options.size.1,
				depth_or_array_layers: 1,
			},
			mip_level_count: 1,
			sample_count: 1,
			dimension: wgpu::TextureDimension::D2,
			format: CANVAS_FORMAT,
			usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
			view_formats: &[],
		});
		self.painter.show(&Show {
			canvas: canvas.texture.clone(),
			depth: canvas.depth.clone(),
			origin: (0, 0),
			picture,
			window: options.size,
			phase: (0, 0),
			rules: options.rules,
			target: target.clone(),
			polygon: None,
			marker: Vec::new(),
			bodies,
			weather: None,
			season_tint: 0.0,
			outlines: Default::default(),
			zoom: 1.0,
		});
		self.context.read_texture_rgba(&target, options.size).map_err(|e| e.to_string())
	}
}
