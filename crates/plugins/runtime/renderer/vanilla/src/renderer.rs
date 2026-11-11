//! Drawing a [`Frame`] into an offscreen texture and reading the picture back.
//!
//! The world pass ([`crate::world_pass`]) draws the sprites of a frame; the final pass ([`crate::final_pass`]) then turns the scene
//! picture into the picture the screen shows. [`TileRenderer`] owns both with the state they keep between pictures, for the programs that
//! draw without the renderer's app: the offscreen example and the probes. The app's systems keep the same pieces as resources.

use std::sync::Mutex;

use pz_render_shared::frame::Frame;
use pz_render_shared::gpu::{GpuContext, GpuError};
use pz_render_shared::output::Picture;
use pz_render_shared::rules::RenderRules;
use pz_render_shared::types::posed_body::PosedBody;
use pz_render_shared::view::{PixelRegion, RenderError, WorldPainter};

use crate::canvas_depth::CanvasDepth;
use crate::final_pass::{FinalPass, FinalPassTarget};
use crate::gpu_timer::GpuTimer;
use crate::model_pass::{ModelPass, draw_bodies};
use crate::targets::{
	COLOUR_FORMAT, WorldTarget, copy_out, make_screen_target, make_world_target, read_back,
};
use crate::window_part::{PartToShow, WindowPart};
use crate::world_pass::{GpuAtlasSlot, WorldPass, WorldPipelines};

const BLACK: wgpu::Color = wgpu::Color::BLACK;

/// The pipelines and the resources that do not change from picture to picture.
pub struct TileRenderer {
	context: GpuContext,
	pipelines: WorldPipelines,
	/// The atlas that lasts for the run, for frames that carry only new sprites.
	persistent_atlas: Mutex<GpuAtlasSlot>,
	/// The depth and stencil buffer of the last canvas size drawn.
	canvas_depth: Mutex<CanvasDepth>,
	final_pass: FinalPass,
	/// The copy of the window's part of a canvas the final pass reads.
	window_part: Mutex<WindowPart>,
	timer: Option<GpuTimer>,
	/// The 3D pass of the bodies, built when a picture first asks for one.
	models: Mutex<Option<ModelPass>>,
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
			canvas_depth: Mutex::new(CanvasDepth::default()),
			final_pass: FinalPass::new(context, COLOUR_FORMAT),
			window_part: Mutex::new(WindowPart::default()),
			timer: GpuTimer::new(context),
			models: Mutex::new(None),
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
		let views = (&target.colour_view, &target.depth_view);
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
					(smallest_key, 0, None),
				);
			},
		);
		let world = target;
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
			(&target.colour_view, &target.depth_view),
			WorldPass::Whole(background),
		);
		target
	}
}

impl WorldPainter for TileRenderer {
	fn paint(
		&self,
		frame: &Frame,
		canvas: &wgpu::Texture,
	) -> Result<(), RenderError> {
		let colour_view = canvas.create_view(&Default::default());
		let depth_view = locked(&self.canvas_depth)
			.view_for_new_canvas(&self.context, (frame.width, frame.height));
		let mut encoder = self.context.device.create_command_encoder(&Default::default());
		self.pipelines.record(
			&self.context,
			&mut locked(&self.persistent_atlas),
			&mut encoder,
			frame,
			(&colour_view, &depth_view),
			WorldPass::Whole(BLACK),
		);
		self.context.queue.submit([encoder.finish()]);
		Ok(())
	}

	fn repaint(
		&self,
		frame: &Frame,
		previous: &wgpu::Texture,
		canvas: &wgpu::Texture,
		region: PixelRegion,
	) -> Result<(), RenderError> {
		let size = (frame.width, frame.height);
		let depth_view = locked(&self.canvas_depth).view_of_kept_canvas(size)?;
		let colour_view = canvas.create_view(&Default::default());
		let mut encoder = self.context.device.create_command_encoder(&Default::default());
		encoder.copy_texture_to_texture(
			previous.as_image_copy(),
			canvas.as_image_copy(),
			wgpu::Extent3d {
				width: size.0,
				height: size.1,
				depth_or_array_layers: 1,
			},
		);
		self.pipelines.record(
			&self.context,
			&mut locked(&self.persistent_atlas),
			&mut encoder,
			frame,
			(&colour_view, &depth_view),
			WorldPass::Region(region),
		);
		self.context.queue.submit([encoder.finish()]);
		Ok(())
	}

	fn show(
		&self,
		canvas: &wgpu::Texture,
		origin: (u32, u32),
		picture: (u32, u32),
		window: (u32, u32),
		rules: &RenderRules,
		target: &wgpu::Texture,
	) {
		locked(&self.window_part).show(
			&self.context,
			&self.final_pass,
			self.timer.as_ref(),
			PartToShow {
				canvas,
				origin,
				picture,
				window,
				rules,
				target,
				marker: &[],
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
