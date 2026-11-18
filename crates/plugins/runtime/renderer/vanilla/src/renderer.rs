//! Drawing a [`Frame`] into an offscreen texture and reading the picture back.
//!
//! The world pass ([`crate::world_pass`]) draws the sprites of a frame; the final pass ([`crate::final_pass`]) then turns the scene
//! picture into the picture the screen shows. [`TileRenderer`] owns both with the state they keep between pictures, for the programs that
//! draw without the renderer's app: the offscreen example and the probes. The app's systems keep the same pieces as resources.

use std::sync::Mutex;

use pz_render_shared::ecs::resources::gpu::Show;
use pz_render_shared::frame::Frame;
use pz_render_shared::gpu::{GpuContext, GpuError};
use pz_render_shared::output::Picture;
use pz_render_shared::types::canvas_textures::CanvasTextures;
use pz_render_shared::types::posed_body::PosedBody;
use pz_render_shared::view::{
	PixelRegion, RenderError, WorldPainter, canvas_colour_view, canvas_floor_view,
	canvas_late_colour_view, canvas_late_depth_view, canvas_outline_view,
};

use crate::canvas_copy::copy_canvas;
use crate::final_pass::{FinalPass, FinalPassTarget};
use crate::gpu_timer::GpuTimer;
use crate::model_pass::{BodyPlace, ModelPass, PictureScale, draw_bodies};
use crate::targets::{
	COLOUR_FORMAT, WorldTarget, copy_out, make_screen_target, make_world_target, read_back,
};
use crate::vision_polygon_pass::{PolygonTarget, VisionPolygonPass, polygon_of};
use crate::fog_pass::FogDepth;
use crate::weather_pass::WeatherPass;
use crate::window_part::{PartToShow, WindowPart};
use crate::world_pass::{GpuAtlasSlot, LateViews, WorldPass, WorldPipelines, WorldViews};

const BLACK: wgpu::Color = wgpu::Color::BLACK;

/// The pipelines and the resources that do not change from picture to picture.
pub struct TileRenderer {
	context: GpuContext,
	pipelines: WorldPipelines,
	/// The atlas that lasts for the run, for frames that carry only new sprites.
	persistent_atlas: Mutex<GpuAtlasSlot>,
	final_pass: FinalPass,
	/// The copy of the window's part of a canvas the final pass reads.
	window_part: Mutex<WindowPart>,
	/// Lays the vision polygon over a whole picture.
	polygon: Mutex<VisionPolygonPass>,
	timer: Option<GpuTimer>,
	/// The 3D pass of the bodies, built when a picture first asks for one.
	models: Mutex<Option<ModelPass>>,
	/// The weather layers laid over a picture, built when a picture first has weather.
	weather: Mutex<Option<WeatherPass>>,
}

fn locked<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
	mutex.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

impl TileRenderer {
	/// Builds the pipelines on a device.
	pub fn new(context: &GpuContext) -> TileRenderer {
		TileRenderer {
			pipelines: WorldPipelines::new(context),
			persistent_atlas: Mutex::new(GpuAtlasSlot::default()),
			final_pass: FinalPass::new(context, COLOUR_FORMAT),
			window_part: Mutex::new(WindowPart::default()),
			polygon: Mutex::new(VisionPolygonPass::new(context)),
			timer: GpuTimer::new(context),
			models: Mutex::new(None),
			weather: Mutex::new(None),
			context: context.clone(),
		}
	}

	/// Draws the frame and reads the picture the screen shows back: the world pass, then the final pass.
	pub fn render(
		&self,
		frame: &Frame,
	) -> Result<Picture, GpuError> {
		self.render_over(frame, [0.0, 0.0, 0.0])
	}

	/// Draws the frame into a texture the caller owns, with no copy to the CPU: the world pass, then the final pass writes the
	/// picture the screen shows. The texture is `Rgba8Unorm` with `RENDER_ATTACHMENT` usage and as large as the frame's window.
	pub fn render_into(
		&self,
		frame: &Frame,
		target: &wgpu::Texture,
	) {
		let mut encoder = self.context.device.create_command_encoder(&Default::default());
		let world = self.record_world_pass(&mut encoder, frame, BLACK);
		self.final_pass.record(
			&self.context,
			&mut encoder,
			&world.colour_view,
			FinalPassTarget {
				output: &target.create_view(&Default::default()),
				window: frame.window,
				phase: (0, 0),
				season_tint: 0.0,
				timestamps: None,
			},
			&frame.rules,
		);
		self.context.queue.submit([encoder.finish()]);
	}

	/// Like [`TileRenderer::render`] with the world pass cleared to another colour, so a test can tell which pixels
	/// no sprite covers completely: they change with the background.
	pub fn render_over(
		&self,
		frame: &Frame,
		background: [f64; 3],
	) -> Result<Picture, GpuError> {
		let [r, g, b] = background;
		let background = wgpu::Color {
			r,
			g,
			b,
			a: 1.0,
		};
		let mut encoder = self.context.device.create_command_encoder(&Default::default());
		let world = self.record_world_pass(&mut encoder, frame, background);
		let (window_width, window_height) = frame.window;
		let screen = make_screen_target(&self.context, window_width, window_height);
		let screen_view = screen.create_view(&Default::default());
		self.final_pass.record(
			&self.context,
			&mut encoder,
			&world.colour_view,
			FinalPassTarget {
				output: &screen_view,
				window: (window_width, window_height),
				phase: (0, 0),
				season_tint: 0.0,
				timestamps: None,
			},
			&frame.rules,
		);
		self.finish(encoder, &screen, window_width, window_height)
	}

	/// Draws the frame and reads the scene picture back before the final pass (for tests of the world pass).
	pub fn render_world_pass(
		&self,
		frame: &Frame,
	) -> Result<Picture, GpuError> {
		let mut encoder = self.context.device.create_command_encoder(&Default::default());
		let world = self.record_world_pass(&mut encoder, frame, BLACK);
		self.finish(encoder, &world.colour, frame.width, frame.height)
	}

	/// Draws the frame's world pass and then the 3D bodies over it with the depth the tiles left, and reads the scene picture back (before the
	/// final pass). `smallest_key` is the key the frame's depths are counted from (`DepthReferences::smallest_key`).
	pub fn render_world_pass_with_bodies(
		&self,
		frame: &Frame,
		bodies: &[PosedBody],
		smallest_key: i32,
	) -> Result<Picture, GpuError> {
		let mut encoder = self.context.device.create_command_encoder(&Default::default());
		let target = make_world_target(&self.context, frame.width, frame.height);
		let mut models = locked(&self.models);
		let models = models.get_or_insert_with(|| ModelPass::new(&self.context));
		let views = WorldViews {
			colour: &target.colour_view,
			floor: &target.floor_view,
			depth: &target.depth_view,
			late: None,
			outline: None,
		};
		self.pipelines.record_between(
			&self.context,
			&mut locked(&self.persistent_atlas),
			&mut encoder,
			frame,
			views,
			WorldPass::Whole(BLACK),
			&mut |encoder| {
				draw_bodies(
					models,
					&self.context,
					encoder,
					bodies,
					views,
					(frame.width, frame.height),
					BodyPlace {
						smallest_key,
						tile_id: 0,
						region: None,
						tiles: None,
						scale: PictureScale::NONE,
					},
				);
			},
		);
		let world = target;
		self.lay_polygon(&mut encoder, &world, frame);
		self.finish(encoder, &world.colour, frame.width, frame.height)
	}

	fn finish(
		&self,
		mut encoder: wgpu::CommandEncoder,
		picture: &wgpu::Texture,
		width: u32,
		height: u32,
	) -> Result<Picture, GpuError> {
		let readback = copy_out(&self.context, &mut encoder, picture, width, height);
		self.context.queue.submit([encoder.finish()]);
		read_back(&self.context, readback, width, height)
	}

	fn record_world_pass(
		&self,
		encoder: &mut wgpu::CommandEncoder,
		frame: &Frame,
		background: wgpu::Color,
	) -> WorldTarget {
		let target = make_world_target(&self.context, frame.width, frame.height);
		self.pipelines.record(
			&self.context,
			&mut locked(&self.persistent_atlas),
			encoder,
			frame,
			WorldViews {
				colour: &target.colour_view,
				floor: &target.floor_view,
				depth: &target.depth_view,
				late: None,
				outline: None,
			},
			WorldPass::Whole(background),
		);
		self.lay_polygon(encoder, &target, frame);
		self.lay_weather(encoder, &target, frame);
		target
	}

	/// Lays the frame's weather (precipitation and cloud) over its world picture, when it has any.
	fn lay_weather(
		&self,
		encoder: &mut wgpu::CommandEncoder,
		world: &WorldTarget,
		frame: &Frame,
	) {
		let Some(weather) = &frame.weather else {
			return;
		};
		locked(&self.weather).get_or_insert_with(|| WeatherPass::new(&self.context)).record(
			&self.context,
			encoder,
			&world.colour_view,
			FogDepth::Held(&world.depth_view),
			(frame.width, frame.height),
			weather,
		);
	}

	/// Lays the frame's vision polygon over its world picture, when it has one.
	fn lay_polygon(
		&self,
		encoder: &mut wgpu::CommandEncoder,
		world: &WorldTarget,
		frame: &Frame,
	) {
		let Some(shadow) = polygon_of(frame) else {
			return;
		};
		locked(&self.polygon).record(
			&self.context,
			encoder,
			&PolygonTarget {
				picture: &world.colour_view,
				floor: &world.floor_view,
				origin: (0, 0),
				size: (frame.width, frame.height),
			},
			shadow,
		);
	}
}

impl WorldPainter for TileRenderer {
	fn paint(
		&self,
		frame: &Frame,
		canvas: CanvasTextures<'_>,
	) -> Result<(), RenderError> {
		let colour_view = canvas_colour_view(canvas.colour);
		let floor_view = canvas_floor_view(canvas.colour);
		let depth_view = canvas.depth.create_view(&Default::default());
		let (late_colour, late_depth) =
			(canvas_late_colour_view(canvas.colour), canvas_late_depth_view(canvas.colour));
		let outline_view = canvas_outline_view(canvas.colour);
		let late_views = LateViews {
			colour: &late_colour,
			depth: &late_depth,
		};
		let mut encoder = self.context.device.create_command_encoder(&Default::default());
		self.pipelines.record(
			&self.context,
			&mut locked(&self.persistent_atlas),
			&mut encoder,
			frame,
			WorldViews {
				colour: &colour_view,
				floor: &floor_view,
				depth: &depth_view,
				late: Some(late_views),
				outline: Some(&outline_view),
			},
			WorldPass::Whole(BLACK),
		);
		self.context.queue.submit([encoder.finish()]);
		Ok(())
	}

	fn repaint(
		&self,
		frame: &Frame,
		previous: CanvasTextures<'_>,
		canvas: CanvasTextures<'_>,
		region: PixelRegion,
	) -> Result<(), RenderError> {
		let colour_view = canvas_colour_view(canvas.colour);
		let floor_view = canvas_floor_view(canvas.colour);
		let depth_view = canvas.depth.create_view(&Default::default());
		let (late_colour, late_depth) =
			(canvas_late_colour_view(canvas.colour), canvas_late_depth_view(canvas.colour));
		let outline_view = canvas_outline_view(canvas.colour);
		let late_views = LateViews {
			colour: &late_colour,
			depth: &late_depth,
		};
		let mut encoder = self.context.device.create_command_encoder(&Default::default());
		copy_canvas(&mut encoder, previous, canvas, (frame.width, frame.height));
		self.pipelines.record(
			&self.context,
			&mut locked(&self.persistent_atlas),
			&mut encoder,
			frame,
			WorldViews {
				colour: &colour_view,
				floor: &floor_view,
				depth: &depth_view,
				late: Some(late_views),
				outline: Some(&outline_view),
			},
			WorldPass::Region(region),
		);
		self.context.queue.submit([encoder.finish()]);
		Ok(())
	}

	fn show(
		&self,
		show: &Show,
	) {
		locked(&self.window_part).show(
			&self.context,
			&self.final_pass,
			self.timer.as_ref(),
			PartToShow {
				canvas: &show.canvas,
				depth: &show.depth,
				origin: show.origin,
				picture: show.picture,
				window: show.window,
				phase: show.phase,
				rules: &show.rules,
				target: &show.target,
				marker: &[],
				polygon: show.polygon.as_deref(),
				bodies: &show.bodies,
				weather: show.weather.as_deref(),
				season_tint: show.season_tint,
				outlines: show.outlines,
				zoom: show.zoom,
			},
		);
	}

	fn measure_gpu_time(
		&self,
		on: bool,
	) {
		if let Some(timer) = &self.timer {
			timer.switch(on);
		}
	}

	fn last_gpu_nanoseconds(&self) -> Option<u64> {
		self.timer.as_ref()?.read(&self.context)
	}
}
