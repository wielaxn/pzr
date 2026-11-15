//! A picture the interface is painted onto frame after frame and that can be read back: the stand-in for the screen when there is no window
//! (the harnesses, the tests, a capture).

use pz_assets::InterfaceTextures;
use pz_render_shared::gpu::{GpuContext, GpuError};
use pz_render_shared::output::Picture;
use pz_ui::{RedrawClock, UiFrame};

use crate::painter::{Background, ModelSource, NoModels, PaintReport, UiPainter};
use crate::pipelines::COLOUR_FORMAT;

/// What is under the interface frame of a screen picture: black.
const BACKGROUND: [f64; 4] = [0.0, 0.0, 0.0, 1.0];
const RGBA_BYTES: u32 = 4;

/// A painter and the picture it paints onto each frame. The clip a frame leaves on outlives it, so frames are painted in order.
pub struct UiScreen {
	context: GpuContext,
	painter: UiPainter,
	texture: wgpu::Texture,
	view: wgpu::TextureView,
	size: (u32, u32),
	redraws: RedrawClock,
}

impl UiScreen {
	/// A screen of `size` pixels on the device.
	pub fn new(
		context: &GpuContext,
		size: (u32, u32),
	) -> UiScreen {
		let texture = context.device.create_texture(&wgpu::TextureDescriptor {
			label: Some("interface screen"),
			size: wgpu::Extent3d {
				width: size.0,
				height: size.1,
				depth_or_array_layers: 1,
			},
			mip_level_count: 1,
			sample_count: 1,
			dimension: wgpu::TextureDimension::D2,
			format: COLOUR_FORMAT,
			usage: wgpu::TextureUsages::RENDER_ATTACHMENT
				| wgpu::TextureUsages::COPY_SRC
				| wgpu::TextureUsages::COPY_DST,
			view_formats: &[],
		});
		let view = texture.create_view(&Default::default());
		UiScreen {
			context: context.clone(),
			painter: UiPainter::new(context),
			texture,
			view,
			size,
			redraws: RedrawClock::default(),
		}
	}

	/// Paints a frame over a cleared screen.
	pub fn paint(
		&mut self,
		frame: &UiFrame,
		textures: &InterfaceTextures,
	) -> PaintReport {
		self.painter.paint(frame, textures, &self.view, self.size, Background::Clear(BACKGROUND))
	}

	/// Paints a frame only when the interface picture is due (spec/ui/render-stage.md G12): a frame that is not due leaves the screen as it is, so it
	/// shows the picture of the last redraw. `interface_frames_per_second` is the option `uiRenderFPS`. Whether the frame was painted.
	/// Paints the engine's own picture first and the interface frame over it (the title screen's background behind the menu).
	pub fn paint_over_background(
		&mut self,
		behind: &UiFrame,
		frame: &UiFrame,
		textures: &InterfaceTextures,
	) -> PaintReport {
		self.paint_over_background_with_models(behind, frame, textures, &mut NoModels)
	}

	/// The same, with the pictures of the frame's model previews asked of `models`.
	pub fn paint_over_background_with_models(
		&mut self,
		behind: &UiFrame,
		frame: &UiFrame,
		textures: &InterfaceTextures,
		models: &mut dyn ModelSource,
	) -> PaintReport {
		self.painter.paint(behind, textures, &self.view, self.size, Background::Clear(BACKGROUND));
		self.painter.paint_with_models(
			frame,
			textures,
			&self.view,
			self.size,
			Background::KeepTarget,
			models,
		)
	}

	pub fn paint_throttled(
		&mut self,
		frame: &UiFrame,
		textures: &InterfaceTextures,
		frames_per_second: f64,
		interface_frames_per_second: f64,
	) -> bool {
		let due = self.redraws.advance(frames_per_second, interface_frames_per_second);
		if due {
			self.paint(frame, textures);
		}
		due
	}

	/// Paints a frame over a picture instead of black: the picture is put on the screen first. It must be as large as the screen. This is how
	/// the interface layer alone is compared with a stock picture whose background the engine draws itself.
	pub fn paint_over(
		&mut self,
		frame: &UiFrame,
		textures: &InterfaceTextures,
		background: &Picture,
	) -> PaintReport {
		self.context.queue.write_texture(
			self.texture.as_image_copy(),
			&background.rgba,
			wgpu::TexelCopyBufferLayout {
				offset: 0,
				bytes_per_row: Some(background.width * RGBA_BYTES),
				rows_per_image: Some(background.height),
			},
			wgpu::Extent3d {
				width: background.width,
				height: background.height,
				depth_or_array_layers: 1,
			},
		);
		self.painter.paint(frame, textures, &self.view, self.size, Background::KeepTarget)
	}

	/// The picture on the screen now, read back from the GPU.
	pub fn read_back(&self) -> Result<Picture, GpuError> {
		self.context.read_texture_rgba(&self.texture, self.size)
	}
}
