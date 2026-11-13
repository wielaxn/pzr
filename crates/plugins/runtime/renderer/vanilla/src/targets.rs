//! The textures a picture is drawn into, and getting a finished picture back from the GPU.

use pz_render_shared::output::Picture;
use pz_render_shared::view::CANVAS_DEPTH_FORMAT;

use pz_render_shared::gpu::{GpuContext, GpuError};

/// The format of every picture: 8 bits per channel, as the screen shows them.
pub const COLOUR_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
const DEPTH_FORMAT: wgpu::TextureFormat = CANVAS_DEPTH_FORMAT;
pub const RGBA_BYTES: u32 = 4;

/// The world pass's colour picture, the picture of what the floors the polygon darkens contributed to it, and the depth and stencil buffer.
pub struct WorldTarget {
	pub colour: wgpu::Texture,
	pub colour_view: wgpu::TextureView,
	pub floor_view: wgpu::TextureView,
	pub depth_view: wgpu::TextureView,
}

fn extent(
	width: u32,
	height: u32,
) -> wgpu::Extent3d {
	wgpu::Extent3d {
		width,
		height,
		depth_or_array_layers: 1,
	}
}

fn describe<'a>(
	label: &'a str,
	format: wgpu::TextureFormat,
	size: wgpu::Extent3d,
	usage: wgpu::TextureUsages,
) -> wgpu::TextureDescriptor<'a> {
	wgpu::TextureDescriptor {
		label: Some(label),
		size,
		mip_level_count: 1,
		sample_count: 1,
		dimension: wgpu::TextureDimension::D2,
		format,
		usage,
		view_formats: &[],
	}
}

/// The picture the world pass draws; the final pass reads it, and a test may copy it out.
pub fn make_world_target(
	context: &GpuContext,
	width: u32,
	height: u32,
) -> WorldTarget {
	let size = extent(width, height);
	let usage = wgpu::TextureUsages::RENDER_ATTACHMENT
		| wgpu::TextureUsages::TEXTURE_BINDING
		| wgpu::TextureUsages::COPY_SRC;
	let colour =
		context.device.create_texture(&describe("world picture", COLOUR_FORMAT, size, usage));
	let floor = context.device.create_texture(&describe(
		"floors of the world picture",
		COLOUR_FORMAT,
		size,
		usage,
	));
	WorldTarget {
		colour_view: colour.create_view(&Default::default()),
		floor_view: floor.create_view(&Default::default()),
		depth_view: make_depth_view(context, width, height),
		colour,
	}
}

/// The depth and stencil buffer of a picture of this size.
pub fn make_depth_view(
	context: &GpuContext,
	width: u32,
	height: u32,
) -> wgpu::TextureView {
	let depth = context.device.create_texture(&describe(
		"depth and stencil",
		DEPTH_FORMAT,
		extent(width, height),
		// the 3D pass reads the depth the tiles left, for the depth test of the body's own samples
		wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
	));
	depth.create_view(&Default::default())
}

/// The picture the final pass draws.
pub fn make_screen_target(
	context: &GpuContext,
	width: u32,
	height: u32,
) -> wgpu::Texture {
	context.device.create_texture(&describe(
		"screen picture",
		COLOUR_FORMAT,
		extent(width, height),
		wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
	))
}

/// The depth stencil format the tile pipelines are built for.
pub const fn depth_format() -> wgpu::TextureFormat {
	DEPTH_FORMAT
}

pub fn upload_texture(
	context: &GpuContext,
	label: &str,
	format: wgpu::TextureFormat,
	size: wgpu::Extent3d,
	data: &[u8],
	bytes_per_texel: u32,
) -> wgpu::Texture {
	let texture = context.device.create_texture(&describe(
		label,
		format,
		size,
		wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
	));
	context.queue.write_texture(
		texture.as_image_copy(),
		data,
		wgpu::TexelCopyBufferLayout {
			offset: 0,
			bytes_per_row: Some(size.width * bytes_per_texel),
			rows_per_image: Some(size.height),
		},
		size,
	);
	texture
}

/// A buffer the picture is copied into, with the padded row length the copy needs.
pub struct Readback {
	buffer: wgpu::Buffer,
	padded_row_bytes: u32,
}

pub fn copy_out(
	context: &GpuContext,
	encoder: &mut wgpu::CommandEncoder,
	texture: &wgpu::Texture,
	width: u32,
	height: u32,
) -> Readback {
	let align = wgpu::COPY_BYTES_PER_ROW_ALIGNMENT;
	let padded_row_bytes = (width * RGBA_BYTES).div_ceil(align) * align;
	let buffer = context.device.create_buffer(&wgpu::BufferDescriptor {
		label: Some("picture readback"),
		size: u64::from(padded_row_bytes) * u64::from(height),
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
				rows_per_image: Some(height),
			},
		},
		wgpu::Extent3d {
			width,
			height,
			depth_or_array_layers: 1,
		},
	);
	Readback {
		buffer,
		padded_row_bytes,
	}
}

pub fn read_back(
	context: &GpuContext,
	readback: Readback,
	width: u32,
	height: u32,
) -> Result<Picture, GpuError> {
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
		.map_err(|e| GpuError(format!("waiting for the GPU failed: {e}")))?;
	receiver
		.recv()
		.map_err(|e| GpuError(format!("the readback callback never ran: {e}")))?
		.map_err(|e| GpuError(format!("cannot map the picture: {e}")))?;
	let mapped =
		slice.get_mapped_range().map_err(|e| GpuError(format!("cannot read the picture: {e}")))?;
	let row_bytes = (width * RGBA_BYTES) as usize;
	let mut rgba = Vec::with_capacity(row_bytes * height as usize);
	for row in mapped.chunks_exact(readback.padded_row_bytes as usize).take(height as usize) {
		rgba.extend_from_slice(&row[..row_bytes]);
	}
	drop(mapped);
	readback.buffer.unmap();
	Ok(Picture {
		width,
		height,
		rgba,
	})
}
