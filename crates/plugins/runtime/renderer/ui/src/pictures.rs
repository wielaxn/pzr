//! The pictures the quads sample from, on the GPU: each is read from the install and uploaded the first time a quad needs it.

use std::collections::HashMap;

use pz_assets::{InterfaceTextures, PictureId};
use pz_render_shared::gpu::GpuContext;

use crate::pipelines::{COLOUR_FORMAT, Pipelines};

const RGBA_BYTES: u32 = 4;

/// A picture on the GPU: its size in pixels and the bindings that sample it.
pub struct GpuPicture {
	pub size: (f32, f32),
	pub bindings: wgpu::BindGroup,
}

/// The pictures uploaded so far, and the plain white one that flat quads sample.
pub struct GpuPictures {
	pictures: HashMap<PictureId, Option<GpuPicture>>,
	white: GpuPicture,
	/// The filters: nearest when enlarged for the pages of the interface packs, linear for loose files (spec/ui/textures.md X9).
	pack_filter: wgpu::Sampler,
	loose_filter: wgpu::Sampler,
}

impl GpuPictures {
	pub fn new(
		context: &GpuContext,
		pipelines: &Pipelines,
	) -> GpuPictures {
		let sampler = |label, magnify| {
			context.device.create_sampler(&wgpu::SamplerDescriptor {
				label: Some(label),
				mag_filter: magnify,
				min_filter: wgpu::FilterMode::Linear,
				..Default::default()
			})
		};
		let pack_filter = sampler("interface pack filter", wgpu::FilterMode::Nearest);
		let loose_filter = sampler("interface loose filter", wgpu::FilterMode::Linear);
		let white = upload(context, pipelines, &pack_filter, 1, 1, &[255; 4], "white");
		GpuPictures {
			pictures: HashMap::new(),
			white,
			pack_filter,
			loose_filter,
		}
	}

	/// The plain white picture of the flat quads.
	pub fn white(&self) -> &GpuPicture {
		&self.white
	}

	/// A picture already uploaded.
	pub fn loaded(
		&self,
		id: PictureId,
	) -> Option<&GpuPicture> {
		self.pictures.get(&id).and_then(Option::as_ref)
	}

	/// The picture, uploaded now if it is the first time; none when the install cannot give it (its quads are left off).
	pub fn get(
		&mut self,
		context: &GpuContext,
		pipelines: &Pipelines,
		textures: &InterfaceTextures,
		id: PictureId,
	) -> Option<&GpuPicture> {
		if !self.pictures.contains_key(&id) {
			let loaded =
				load(context, pipelines, textures, id, &self.pack_filter, &self.loose_filter);
			self.pictures.insert(id, loaded);
		}
		self.pictures.get(&id).and_then(Option::as_ref)
	}
}

fn load(
	context: &GpuContext,
	pipelines: &Pipelines,
	textures: &InterfaceTextures,
	id: PictureId,
	pack_filter: &wgpu::Sampler,
	loose_filter: &wgpu::Sampler,
) -> Option<GpuPicture> {
	let magnifies_nearest = textures.picture_source(id)?.magnifies_nearest();
	let image = textures.load_picture(id).ok()?;
	let filter = if magnifies_nearest {
		pack_filter
	} else {
		loose_filter
	};
	Some(upload(
		context,
		pipelines,
		filter,
		image.width,
		image.height,
		&image.pixels,
		"interface picture",
	))
}

fn upload(
	context: &GpuContext,
	pipelines: &Pipelines,
	filter: &wgpu::Sampler,
	width: u32,
	height: u32,
	pixels: &[u8],
	label: &str,
) -> GpuPicture {
	let size = wgpu::Extent3d {
		width,
		height,
		depth_or_array_layers: 1,
	};
	let texture = context.device.create_texture(&wgpu::TextureDescriptor {
		label: Some(label),
		size,
		mip_level_count: 1,
		sample_count: 1,
		dimension: wgpu::TextureDimension::D2,
		format: COLOUR_FORMAT,
		usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
		view_formats: &[],
	});
	context.queue.write_texture(
		texture.as_image_copy(),
		pixels,
		wgpu::TexelCopyBufferLayout {
			offset: 0,
			bytes_per_row: Some(width * RGBA_BYTES),
			rows_per_image: Some(height),
		},
		size,
	);
	let view = texture.create_view(&Default::default());
	let bindings = context.device.create_bind_group(&wgpu::BindGroupDescriptor {
		label: Some(label),
		layout: &pipelines.picture_layout,
		entries: &[
			wgpu::BindGroupEntry {
				binding: 0,
				resource: wgpu::BindingResource::TextureView(&view),
			},
			wgpu::BindGroupEntry {
				binding: 1,
				resource: wgpu::BindingResource::Sampler(filter),
			},
		],
	});
	GpuPicture {
		size: (width as f32, height as f32),
		bindings,
	}
}
