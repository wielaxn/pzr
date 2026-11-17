//! Putting the renderer's finished picture on the window.
//!
//! The display owns the picture texture the view draws into ([`Display::picture_target`]); the view hands over the picture the
//! screen shows (final-pass.md: already through the colour curve), as 8-bit RGBA, with no copy to the CPU. The window's swapchain must therefore not apply a colour conversion of its own, so only a non-sRGB format is
//! used, and the picture is copied pixel for pixel with no filtering. At a zoom of 1.0 the window then shows exactly
//! the pixels of the offscreen path.

use std::time::{Duration, Instant};

use pz_render_shared::gpu::GpuContext;
use pz_render_shared::output::Picture;

use crate::logic::present_times::{AcquireOutcome, PresentTimes};
use crate::logic::texture_fit::size_within_limit;

const SHADER: &str = include_str!("blit.wgsl");
const PICTURE_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
const BYTES_PER_PIXEL: u32 = 4;
/// The colour of the window while the world loads: a dark grey-blue.
const LOADING_COLOUR: [f64; 3] = [0.07, 0.08, 0.1];
/// Frames the display may queue ahead of the screen. 2 keeps the camera's reaction short.
const FRAME_LATENCY: u32 = 2;

/// What happened to a frame handed to [`Display::present`].
pub enum Presented {
	/// On its way to the screen; the picture as the window got it when a capture was asked for.
	Shown(Option<Picture>),
	/// The window cannot be drawn to right now (minimised, or the surface needs to be made again); try again.
	Skipped,
}

/// The swapchain's answer to a request for an image, and how long the request took.
struct Acquired {
	outcome: AcquireOutcome,
	took: Duration,
}

impl Acquired {
	/// The times of a present that put nothing on the image (yet): only the request took time.
	fn without_picture(&self) -> PresentTimes {
		PresentTimes {
			outcome: self.outcome,
			acquire: self.took,
			blit: Duration::ZERO,
			present: Duration::ZERO,
		}
	}
}

/// The window's swapchain and the pipeline that fills it.
pub struct Display {
	context: GpuContext,
	surface: wgpu::Surface<'static>,
	config: wgpu::SurfaceConfiguration,
	/// The present modes the surface offers, so the vertical sync can be switched while the window runs.
	offered_present_modes: Vec<wgpu::PresentMode>,
	pipeline: wgpu::RenderPipeline,
	bind_group_layout: wgpu::BindGroupLayout,
	/// The texture the view draws into, kept for the next picture of the same size.
	picture_texture: Option<(wgpu::Texture, (u32, u32))>,
	/// The texture the interface is laid over a copy of the picture on, so the picture itself stays the world's alone for the next frame.
	overlay_texture: Option<(wgpu::Texture, (u32, u32))>,
	paced_by_display: bool,
	/// What the last present or loading picture did, for the frame trace.
	last_present: Option<PresentTimes>,
}

impl Display {
	/// Sets the swapchain up at `size` pixels.
	pub fn new(
		context: &GpuContext,
		surface: wgpu::Surface<'static>,
		adapter: &wgpu::Adapter,
		size: (u32, u32),
		vsync: bool,
	) -> Result<Display, String> {
		let capabilities = surface.get_capabilities(adapter);
		let format = capabilities
			.formats
			.iter()
			.copied()
			.find(|f| {
				matches!(f, wgpu::TextureFormat::Rgba8Unorm | wgpu::TextureFormat::Bgra8Unorm)
			})
			.ok_or(format!(
				"the window offers no plain 8-bit format (only {:?})",
				capabilities.formats
			))?;
		let present_mode = choose_present_mode(&capabilities.present_modes, vsync);
		let mut usage = wgpu::TextureUsages::RENDER_ATTACHMENT;
		if capabilities.usages.contains(wgpu::TextureUsages::COPY_SRC) {
			usage |= wgpu::TextureUsages::COPY_SRC;
		}
		// pzr:dev D054 a window larger than the device's texture limit gets a swapchain and picture at the limit instead of a device error
		let size = size_within_limit(size, context.max_texture_side());
		let mut config = surface
			.get_default_config(adapter, size.0, size.1)
			.ok_or("the window cannot be drawn to by this GPU")?;
		config.format = format;
		config.usage = usage;
		config.present_mode = present_mode;
		config.desired_maximum_frame_latency = FRAME_LATENCY;
		surface.configure(&context.device, &config);
		let (pipeline, bind_group_layout) = make_pipeline(context, format);
		Ok(Display {
			context: context.clone(),
			surface,
			config,
			offered_present_modes: capabilities.present_modes.clone(),
			pipeline,
			bind_group_layout,
			picture_texture: None,
			overlay_texture: None,
			paced_by_display: present_mode == wgpu::PresentMode::Fifo,
			last_present: None,
		})
	}

	/// Switches the wait for the display's refresh on or off (the option `vsync`); the display keeps waiting when it offers no way not to.
	pub fn set_vsync(
		&mut self,
		vsync: bool,
	) {
		let mode = choose_present_mode(&self.offered_present_modes, vsync);
		if mode == self.config.present_mode {
			return;
		}
		self.config.present_mode = mode;
		self.paced_by_display = mode == wgpu::PresentMode::Fifo;
		self.surface.configure(&self.context.device, &self.config);
	}

	/// The swapchain's size in pixels.
	pub fn size(&self) -> (u32, u32) {
		(self.config.width, self.config.height)
	}

	/// The largest side of a texture the device makes: the pictures asked for are cut to it.
	pub fn texture_limit(&self) -> u32 {
		self.context.max_texture_side()
	}

	/// The mode pictures are shown with, for logs.
	pub fn present_mode(&self) -> wgpu::PresentMode {
		self.config.present_mode
	}

	/// The format of the swapchain, for logs.
	pub fn format(&self) -> wgpu::TextureFormat {
		self.config.format
	}

	/// Whether the display's refresh paces the frames (vertical sync); otherwise only `--fps-limit` and the pass floor hold the loop.
	pub fn is_paced_by_display(&self) -> bool {
		self.paced_by_display
	}

	/// Makes the swapchain `size` pixels. A size of zero (minimised) is left alone. True when the size changed.
	pub fn resize(
		&mut self,
		size: (u32, u32),
	) -> bool {
		// pzr:dev D054 as in `Display::new`: no swapchain side beyond the device's texture limit
		let size = size_within_limit(size, self.context.max_texture_side());
		if size.0 == 0 || size.1 == 0 || size == self.size() {
			return false;
		}
		self.config.width = size.0;
		self.config.height = size.1;
		self.surface.configure(&self.context.device, &self.config);
		true
	}

	/// The texture the next picture is drawn into: as large as the swapchain, `Rgba8Unorm`, drawn to by the view and read by the
	/// blit. A new texture is empty, so the caller draws again after a resize.
	pub fn picture_target(&mut self) -> &wgpu::Texture {
		let size = self.size();
		if self.picture_texture.as_ref().is_none_or(|(_, have)| *have != size) {
			let texture = self.context.device.create_texture(&wgpu::TextureDescriptor {
				label: Some("picture to show"),
				size: wgpu::Extent3d {
					width: size.0,
					height: size.1,
					depth_or_array_layers: 1,
				},
				mip_level_count: 1,
				sample_count: 1,
				dimension: wgpu::TextureDimension::D2,
				format: PICTURE_FORMAT,
				usage: wgpu::TextureUsages::RENDER_ATTACHMENT
					| wgpu::TextureUsages::TEXTURE_BINDING
					| wgpu::TextureUsages::COPY_SRC,
				view_formats: &[],
			});
			self.picture_texture = Some((texture, size));
		}
		&self.picture_texture.as_ref().expect("the texture was just made").0
	}

	/// A copy of the picture to lay the interface over: the picture is copied into it now, and [`Display::present_overlay`] shows it. The picture itself is
	/// left as the view drew it.
	pub fn overlay_target(&mut self) -> &wgpu::Texture {
		let size = self.size();
		self.picture_target();
		if self.overlay_texture.as_ref().is_none_or(|(_, have)| *have != size) {
			let texture = self.context.device.create_texture(&wgpu::TextureDescriptor {
				label: Some("picture with the interface"),
				size: wgpu::Extent3d {
					width: size.0,
					height: size.1,
					depth_or_array_layers: 1,
				},
				mip_level_count: 1,
				sample_count: 1,
				dimension: wgpu::TextureDimension::D2,
				format: PICTURE_FORMAT,
				usage: wgpu::TextureUsages::RENDER_ATTACHMENT
					| wgpu::TextureUsages::TEXTURE_BINDING
					| wgpu::TextureUsages::COPY_DST,
				view_formats: &[],
			});
			self.overlay_texture = Some((texture, size));
		}
		let picture = &self.picture_texture.as_ref().expect("the picture was just made").0;
		let overlay = &self.overlay_texture.as_ref().expect("the overlay was just made").0;
		let mut encoder = self.context.device.create_command_encoder(&Default::default());
		encoder.copy_texture_to_texture(
			picture.as_image_copy(),
			overlay.as_image_copy(),
			wgpu::Extent3d {
				width: size.0,
				height: size.1,
				depth_or_array_layers: 1,
			},
		);
		self.context.queue.submit([encoder.finish()]);
		&self.overlay_texture.as_ref().expect("the overlay was just made").0
	}

	/// Shows a plain dark picture, so a window that has nothing to show yet (the world is still loading) is not left black or undrawn.
	pub fn present_loading(&mut self) -> Result<Presented, String> {
		let (frame, acquired) = self.acquire();
		let Some(frame) = frame else {
			self.last_present = Some(acquired.without_picture());
			return Ok(Presented::Skipped);
		};
		let view = frame.texture.create_view(&Default::default());
		let mut encoder = self.context.device.create_command_encoder(&Default::default());
		let [red, green, blue] = LOADING_COLOUR;
		encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
			label: Some("loading"),
			color_attachments: &[Some(wgpu::RenderPassColorAttachment {
				view: &view,
				depth_slice: None,
				resolve_target: None,
				ops: wgpu::Operations {
					load: wgpu::LoadOp::Clear(wgpu::Color {
						r: red,
						g: green,
						b: blue,
						a: 1.0,
					}),
					store: wgpu::StoreOp::Store,
				},
			})],
			depth_stencil_attachment: None,
			timestamp_writes: None,
			occlusion_query_set: None,
			multiview_mask: None,
		});
		self.context.queue.submit([encoder.finish()]);
		self.context.queue.present(frame);
		self.last_present = Some(acquired.without_picture());
		Ok(Presented::Shown(None))
	}

	/// Shows the picture texture on the window. With `capture`, also reads back what the window got.
	pub fn present(
		&mut self,
		capture: bool,
	) -> Result<Presented, String> {
		let source = self.picture_target().create_view(&Default::default());
		self.present_view(source, capture)
	}

	/// Shows the copy of the picture the interface was laid over ([`Display::overlay_target`]) on the window.
	pub fn present_overlay(
		&mut self,
		capture: bool,
	) -> Result<Presented, String> {
		self.overlay_target_ready()?;
		let source = self
			.overlay_texture
			.as_ref()
			.expect("the overlay was made before it is shown")
			.0
			.create_view(&Default::default());
		self.present_view(source, capture)
	}

	fn overlay_target_ready(&self) -> Result<(), String> {
		self.overlay_texture
			.as_ref()
			.map(|_| ())
			.ok_or_else(|| "no interface was laid over the picture".to_owned())
	}

	fn present_view(
		&mut self,
		source: wgpu::TextureView,
		capture: bool,
	) -> Result<Presented, String> {
		let size = self.size();
		let (frame, acquired) = self.acquire();
		let Some(frame) = frame else {
			self.last_present = Some(acquired.without_picture());
			return Ok(Presented::Skipped);
		};
		let blit_started = Instant::now();
		let view = frame.texture.create_view(&Default::default());
		let mut encoder = self.context.device.create_command_encoder(&Default::default());
		self.record_blit(&mut encoder, &source, &view);
		let readback = (capture && self.can_capture())
			.then(|| copy_to_buffer(&self.context, &mut encoder, &frame.texture, size));
		self.context.queue.submit([encoder.finish()]);
		let present_started = Instant::now();
		self.context.queue.present(frame);
		self.last_present = Some(PresentTimes {
			blit: present_started.duration_since(blit_started),
			present: present_started.elapsed(),
			..acquired.without_picture()
		});
		match readback {
			Some(readback) => Ok(Presented::Shown(Some(self.finish_capture(readback)?))),
			None if capture => {
				Err("the window's surface cannot be read back (no copy usage)".to_owned())
			}
			None => Ok(Presented::Shown(None)),
		}
	}

	fn can_capture(&self) -> bool {
		self.config.usage.contains(wgpu::TextureUsages::COPY_SRC)
	}

	/// What the last present or loading picture did: the swapchain's answer and the time of each step. `None` before the first one.
	pub fn last_present(&self) -> Option<PresentTimes> {
		self.last_present
	}

	/// The next surface texture, or `None` when the frame should be skipped; with the swapchain's answer and the time the request took.
	fn acquire(&mut self) -> (Option<wgpu::SurfaceTexture>, Acquired) {
		use wgpu::CurrentSurfaceTexture as Current;
		let started = Instant::now();
		let (frame, outcome) = match self.surface.get_current_texture() {
			Current::Success(frame) => (Some(frame), AcquireOutcome::Success),
			Current::Suboptimal(frame) => {
				self.surface.configure(&self.context.device, &self.config);
				(Some(frame), AcquireOutcome::Suboptimal)
			}
			Current::Outdated => {
				self.surface.configure(&self.context.device, &self.config);
				(None, AcquireOutcome::Outdated)
			}
			Current::Lost => {
				self.surface.configure(&self.context.device, &self.config);
				(None, AcquireOutcome::Lost)
			}
			Current::Timeout => (None, AcquireOutcome::Timeout),
			Current::Occluded => (None, AcquireOutcome::Occluded),
			Current::Validation => (None, AcquireOutcome::Validation),
		};
		(
			frame,
			Acquired {
				outcome,
				took: started.elapsed(),
			},
		)
	}

	fn record_blit(
		&self,
		encoder: &mut wgpu::CommandEncoder,
		source: &wgpu::TextureView,
		target: &wgpu::TextureView,
	) {
		let bindings = self.context.device.create_bind_group(&wgpu::BindGroupDescriptor {
			label: Some("blit bindings"),
			layout: &self.bind_group_layout,
			entries: &[wgpu::BindGroupEntry {
				binding: 0,
				resource: wgpu::BindingResource::TextureView(source),
			}],
		});
		let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
			label: Some("show picture"),
			color_attachments: &[Some(wgpu::RenderPassColorAttachment {
				view: target,
				depth_slice: None,
				resolve_target: None,
				ops: wgpu::Operations {
					load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
					store: wgpu::StoreOp::Store,
				},
			})],
			depth_stencil_attachment: None,
			timestamp_writes: None,
			occlusion_query_set: None,
			multiview_mask: None,
		});
		pass.set_pipeline(&self.pipeline);
		pass.set_bind_group(0, &bindings, &[]);
		pass.draw(0..3, 0..1);
	}

	fn finish_capture(
		&self,
		readback: Readback,
	) -> Result<Picture, String> {
		let mut picture = read_back(&self.context, readback, self.size())?;
		if self.config.format == wgpu::TextureFormat::Bgra8Unorm {
			for pixel in picture.rgba.as_chunks_mut::<{ BYTES_PER_PIXEL as usize }>().0 {
				pixel.swap(0, 2);
			}
		}
		Ok(picture)
	}
}

/// Fifo (wait for the refresh, never tears) unless the player asked not to wait and the display allows it.
fn choose_present_mode(
	offered: &[wgpu::PresentMode],
	vsync: bool,
) -> wgpu::PresentMode {
	let wanted = if vsync {
		wgpu::PresentMode::Fifo
	} else {
		wgpu::PresentMode::Immediate
	};
	if offered.contains(&wanted) {
		wanted
	} else {
		wgpu::PresentMode::Fifo
	}
}

fn make_pipeline(
	context: &GpuContext,
	format: wgpu::TextureFormat,
) -> (wgpu::RenderPipeline, wgpu::BindGroupLayout) {
	let device = &context.device;
	let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
		label: Some("blit shader"),
		source: wgpu::ShaderSource::Wgsl(SHADER.into()),
	});
	let bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
		label: Some("blit bindings"),
		entries: &[wgpu::BindGroupLayoutEntry {
			binding: 0,
			visibility: wgpu::ShaderStages::FRAGMENT,
			ty: wgpu::BindingType::Texture {
				sample_type: wgpu::TextureSampleType::Float {
					filterable: false,
				},
				view_dimension: wgpu::TextureViewDimension::D2,
				multisampled: false,
			},
			count: None,
		}],
	});
	let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
		label: Some("blit layout"),
		bind_group_layouts: &[Some(&bind_group_layout)],
		immediate_size: 0,
	});
	let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
		label: Some("blit pipeline"),
		layout: Some(&layout),
		vertex: wgpu::VertexState {
			module: &module,
			entry_point: Some("vertex_main"),
			compilation_options: Default::default(),
			buffers: &[],
		},
		primitive: wgpu::PrimitiveState::default(),
		depth_stencil: None,
		multisample: wgpu::MultisampleState::default(),
		fragment: Some(wgpu::FragmentState {
			module: &module,
			entry_point: Some("fragment_main"),
			compilation_options: Default::default(),
			targets: &[Some(wgpu::ColorTargetState {
				format,
				blend: None,
				write_mask: wgpu::ColorWrites::ALL,
			})],
		}),
		multiview_mask: None,
		cache: None,
	});
	(pipeline, bind_group_layout)
}

/// A buffer the window's picture is copied into, with the padded row length the copy needs.
struct Readback {
	buffer: wgpu::Buffer,
	padded_row_bytes: u32,
}

fn copy_to_buffer(
	context: &GpuContext,
	encoder: &mut wgpu::CommandEncoder,
	texture: &wgpu::Texture,
	size: (u32, u32),
) -> Readback {
	let align = wgpu::COPY_BYTES_PER_ROW_ALIGNMENT;
	let padded_row_bytes = (size.0 * BYTES_PER_PIXEL).div_ceil(align) * align;
	let buffer = context.device.create_buffer(&wgpu::BufferDescriptor {
		label: Some("window picture readback"),
		size: u64::from(padded_row_bytes) * u64::from(size.1),
		usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
		mapped_at_creation: false,
	});
	encoder.copy_texture_to_buffer(
		texture.as_image_copy(),
		wgpu::TexelCopyBufferInfo {
			buffer: &buffer,
			layout: wgpu::TexelCopyBufferLayout {
				offset: 0,
				bytes_per_row: Some(padded_row_bytes),
				rows_per_image: Some(size.1),
			},
		},
		wgpu::Extent3d {
			width: size.0,
			height: size.1,
			depth_or_array_layers: 1,
		},
	);
	Readback {
		buffer,
		padded_row_bytes,
	}
}

fn read_back(
	context: &GpuContext,
	readback: Readback,
	size: (u32, u32),
) -> Result<Picture, String> {
	let slice = readback.buffer.slice(..);
	let (sender, receiver) = std::sync::mpsc::channel();
	slice.map_async(wgpu::MapMode::Read, move |result| {
		let _ = sender.send(result);
	});
	context
		.device
		.poll(wgpu::PollType::Wait {
			submission_index: None,
			timeout: None,
		})
		.map_err(|e| format!("waiting for the GPU failed: {e}"))?;
	receiver
		.recv()
		.map_err(|e| format!("the readback callback never ran: {e}"))?
		.map_err(|e| format!("cannot map the window picture: {e}"))?;
	let mapped =
		slice.get_mapped_range().map_err(|e| format!("cannot read the window picture: {e}"))?;
	let row_bytes = (size.0 * BYTES_PER_PIXEL) as usize;
	let mut rgba = Vec::with_capacity(row_bytes * size.1 as usize);
	for row in mapped.chunks_exact(readback.padded_row_bytes as usize).take(size.1 as usize) {
		rgba.extend_from_slice(&row[..row_bytes]);
	}
	drop(mapped);
	readback.buffer.unmap();
	Ok(Picture {
		width: size.0,
		height: size.1,
		rgba,
	})
}

#[cfg(test)]
mod tests {
	use super::*;
	use wgpu::PresentMode::{Fifo, Immediate, Mailbox};

	#[test]
	fn vsync_waits_for_the_refresh() {
		assert_eq!(choose_present_mode(&[Immediate, Fifo], true), Fifo);
	}

	#[test]
	fn without_vsync_the_display_is_not_waited_for_when_it_allows_it() {
		assert_eq!(choose_present_mode(&[Fifo, Immediate], false), Immediate);
		assert_eq!(choose_present_mode(&[Fifo, Mailbox], false), Fifo);
	}
}
