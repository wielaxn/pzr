//! The GPU a view draws on: a device and queue with the adapter's name, opened without a window (hardware if there is one, else
//! a software adapter) or built from the parts a window client opened itself.

use std::fmt;

use super::block_on::block_on;
use super::video_memory::free_video_bytes;
use crate::frame::CanvasBudget;
use crate::output::Picture;

/// Which kind of adapter to ask for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AdapterPreference {
	/// The best hardware adapter, then a software one if there is no hardware.
	Automatic,
	/// Only a software adapter (a fallback implementation such as a CPU Vulkan driver).
	SoftwareOnly,
}

/// A GPU device and queue. A window client opens its own device on an adapter that can present to its surface and hands the parts
/// to [`GpuContext::from_parts`]. Cloning shares the device and queue, which may be used from several threads.
#[derive(Clone)]
pub struct GpuContext {
	pub device: wgpu::Device,
	pub queue: wgpu::Queue,
	pub adapter_name: String,
	pub backend: String,
	/// The adapter is a software implementation (no GPU found, or asked for).
	pub software: bool,
	/// What the adapter is, for the video memory question.
	pub adapter_info: wgpu::AdapterInfo,
}

/// Why no GPU could be opened.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GpuError(pub String);

impl fmt::Display for GpuError {
	fn fmt(
		&self,
		f: &mut fmt::Formatter<'_>,
	) -> fmt::Result {
		f.write_str(&self.0)
	}
}

impl std::error::Error for GpuError {}

impl GpuContext {
	/// A context over a device a caller opened itself. `software` says the adapter is a software implementation.
	pub fn from_parts(
		device: wgpu::Device,
		queue: wgpu::Queue,
		adapter: &wgpu::AdapterInfo,
		software: bool,
	) -> GpuContext {
		super::allocator_report::start_if_asked(&device);
		GpuContext {
			device,
			queue,
			adapter_name: adapter.name.clone(),
			backend: format!("{:?}", adapter.backend),
			software,
			adapter_info: adapter.clone(),
		}
	}

	/// The largest side of a 2D texture the device allows.
	pub fn max_texture_side(&self) -> u32 {
		self.device.limits().max_texture_dimension_2d
	}

	/// The sizes the scrolling picture may use here: the texture limit of the device and the video memory free now (asked of the system once
	/// per call; it costs a program start on an Nvidia adapter, so ask once per run).
	pub fn canvas_budget(&self) -> CanvasBudget {
		CanvasBudget::choose(self.max_texture_side(), free_video_bytes(&self.adapter_info))
	}

	/// Waits until the GPU has finished everything submitted so far (the timing log measures the GPU's share with it).
	pub fn wait_until_idle(&self) {
		let _ = self.device.poll(wgpu::PollType::Wait {
			submission_index: None,
			timeout: None,
		});
	}

	/// Reads a texture of `Rgba8Unorm` pixels back to the CPU (the texture needs `COPY_SRC`). Waits for the GPU.
	pub fn read_texture_rgba(
		&self,
		texture: &wgpu::Texture,
		size: (u32, u32),
	) -> Result<Picture, GpuError> {
		let align = wgpu::COPY_BYTES_PER_ROW_ALIGNMENT;
		let row_bytes = (size.0 * 4) as usize;
		let padded = (size.0 * 4).div_ceil(align) * align;
		let buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
			label: Some("texture readback"),
			size: u64::from(padded) * u64::from(size.1),
			usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
			mapped_at_creation: false,
		});
		let mut encoder = self.device.create_command_encoder(&Default::default());
		encoder.copy_texture_to_buffer(
			texture.as_image_copy(),
			wgpu::TexelCopyBufferInfo {
				buffer: &buffer,
				layout: wgpu::TexelCopyBufferLayout {
					offset: 0,
					bytes_per_row: Some(padded),
					rows_per_image: Some(size.1),
				},
			},
			wgpu::Extent3d {
				width: size.0,
				height: size.1,
				depth_or_array_layers: 1,
			},
		);
		self.queue.submit([encoder.finish()]);
		let slice = buffer.slice(..);
		let (sender, receiver) = std::sync::mpsc::channel();
		slice.map_async(wgpu::MapMode::Read, move |result| {
			let _ = sender.send(result);
		});
		self.wait_until_idle();
		receiver
			.recv()
			.map_err(|e| GpuError(format!("the readback never finished: {e}")))?
			.map_err(|e| GpuError(format!("cannot map the texture: {e}")))?;
		let mapped = slice
			.get_mapped_range()
			.map_err(|e| GpuError(format!("cannot read the texture: {e}")))?;
		let mut rgba = Vec::with_capacity(row_bytes * size.1 as usize);
		for row in mapped.chunks_exact(padded as usize).take(size.1 as usize) {
			rgba.extend_from_slice(&row[..row_bytes]);
		}
		drop(mapped);
		buffer.unmap();
		Ok(Picture {
			width: size.0,
			height: size.1,
			rgba,
		})
	}

	/// Opens a device. With [`AdapterPreference::Automatic`] a missing hardware adapter falls back to software.
	pub fn open(preference: AdapterPreference) -> Result<GpuContext, GpuError> {
		let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
			backends: wgpu::Backends::VULKAN,
			..wgpu::InstanceDescriptor::new_without_display_handle()
		});
		let hardware = match preference {
			AdapterPreference::Automatic => request_adapter(&instance, false),
			AdapterPreference::SoftwareOnly => None,
		};
		let (adapter, software) = match hardware {
			Some(adapter) => (adapter, false),
			None => match request_adapter(&instance, true) {
				Some(adapter) => (adapter, true),
				None => {
					return Err(GpuError(
						"no Vulkan adapter found, hardware or software".to_owned(),
					));
				}
			},
		};
		let info = adapter.get_info();
		let (device, queue) = block_on(adapter.request_device(&wgpu::DeviceDescriptor {
			label: Some("pzr offscreen device"),
			..Default::default()
		}))
		.map_err(|e| GpuError(format!("cannot open {}: {e}", info.name)))?;
		Ok(GpuContext::from_parts(device, queue, &info, software))
	}
}

fn request_adapter(
	instance: &wgpu::Instance,
	software: bool,
) -> Option<wgpu::Adapter> {
	block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
		power_preference: wgpu::PowerPreference::HighPerformance,
		force_fallback_adapter: software,
		compatible_surface: None,
		..Default::default()
	}))
	.ok()
}
