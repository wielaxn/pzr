//! The pictures the quads sample from, on the GPU: each is read from the install and uploaded the first time a quad needs it.

use std::collections::HashMap;

use pz_assets::{InterfaceTextures, LivePicture, PictureId};
use pz_ui::model_element;
use pz_render_shared::gpu::GpuContext;

use crate::pipelines::{COLOUR_FORMAT, Pipelines};

const RGBA_BYTES: u32 = 4;

/// A picture on the GPU: its size in pixels and the bindings that sample it.
pub struct GpuPicture {
	pub size: (f32, f32),
	pub bindings: wgpu::BindGroup,
}

/// A picture the engine replaces while it runs (a playing video): its texture, which each new picture is written into, and the revision on the
/// GPU now.
struct LiveGpuPicture {
	revision: u64,
	texture: wgpu::Texture,
	picture: GpuPicture,
}

/// The pictures uploaded so far, and the plain white one that flat quads sample.
pub struct GpuPictures {
	pictures: HashMap<PictureId, Option<GpuPicture>>,
	live: HashMap<PictureId, LiveGpuPicture>,
	/// The textures the live pictures were taken from: a Lua world made again has its own, and its live picture numbers start over.
	live_source: usize,
	/// The pictures the 3D pass made for the model previews of the frame being painted.
	models: HashMap<PictureId, GpuPicture>,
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
			live: HashMap::new(),
			live_source: 0,
			models: HashMap::new(),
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
		self.pictures
			.get(&id)
			.and_then(Option::as_ref)
			.or_else(|| self.live.get(&id).map(|live| &live.picture))
			.or_else(|| self.models.get(&id))
	}

	/// Forgets the model pictures of the last frame.
	pub fn clear_models(&mut self) {
		self.models.clear();
	}

	/// Takes the picture the 3D pass made for a model preview (a view of a texture of `size` pixels, premultiplied) as the picture `id` for this frame.
	pub fn set_model(
		&mut self,
		context: &GpuContext,
		pipelines: &Pipelines,
		id: PictureId,
		view: &wgpu::TextureView,
		size: (u32, u32),
	) {
		let bindings = context.device.create_bind_group(&wgpu::BindGroupDescriptor {
			label: Some("model picture"),
			layout: &pipelines.picture_layout,
			entries: &[
				wgpu::BindGroupEntry {
					binding: 0,
					resource: wgpu::BindingResource::TextureView(view),
				},
				wgpu::BindGroupEntry {
					binding: 1,
					resource: wgpu::BindingResource::Sampler(&self.loose_filter),
				},
			],
		});
		self.models.insert(
			id,
			GpuPicture {
				size: (size.0 as f32, size.1 as f32),
				bindings,
			},
		);
	}

	/// The picture, uploaded now if it is the first time; none when the install cannot give it (its quads are left off).
	pub fn get(
		&mut self,
		context: &GpuContext,
		pipelines: &Pipelines,
		textures: &InterfaceTextures,
		id: PictureId,
	) -> Option<&GpuPicture> {
		if model_element(id).is_some() {
			return self.models.get(&id);
		}
		self.forget_live_pictures_of_other_textures(textures);
		if let Some(live) = textures.live_picture(id) {
			self.refresh_live(context, pipelines, id, live.as_ref());
			return self.live.get(&id).map(|live| &live.picture);
		}
		if !self.pictures.contains_key(&id) {
			let loaded =
				load(context, pipelines, textures, id, &self.pack_filter, &self.loose_filter);
			self.pictures.insert(id, loaded);
		}
		self.pictures.get(&id).and_then(Option::as_ref)
	}
}

impl GpuPictures {
	/// A live picture number belongs to the textures that registered it, so the uploads of other textures are dropped when the textures change: the same
	/// number in a Lua world made again is another video.
	fn forget_live_pictures_of_other_textures(
		&mut self,
		textures: &InterfaceTextures,
	) {
		let source = std::ptr::from_ref(textures) as usize;
		if self.live_source != source {
			self.live.clear();
			self.live_source = source;
		}
	}

	/// Writes the live picture's current pixels to the GPU when its revision moved. A picture with no pixels (released) is left as it was.
	fn refresh_live(
		&mut self,
		context: &GpuContext,
		pipelines: &Pipelines,
		id: PictureId,
		live: &dyn LivePicture,
	) {
		let (width, height) = live.size();
		let frame = live.current();
		if frame.pixels.len() != width as usize * height as usize * RGBA_BYTES as usize {
			return;
		}
		if let Some(known) = self.live.get_mut(&id) {
			if known.revision != frame.revision {
				write_pixels(context, &known.texture, width, height, &frame.pixels);
				known.revision = frame.revision;
			}
			return;
		}
		let (texture, picture) =
			upload_with_texture(context, pipelines, &self.loose_filter, width, height, &frame.pixels, "live picture");
		self.live.insert(id, LiveGpuPicture { revision: frame.revision, texture, picture });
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
	upload_with_texture(context, pipelines, filter, width, height, pixels, label).1
}

/// Uploads a picture and also hands back its texture, for a picture whose pixels are written again later.
fn upload_with_texture(
	context: &GpuContext,
	pipelines: &Pipelines,
	filter: &wgpu::Sampler,
	width: u32,
	height: u32,
	pixels: &[u8],
	label: &str,
) -> (wgpu::Texture, GpuPicture) {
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
	write_pixels(context, &texture, width, height, pixels);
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
	let picture = GpuPicture {
		size: (width as f32, height as f32),
		bindings,
	};
	(texture, picture)
}

/// Writes a whole picture's pixels into its texture.
fn write_pixels(
	context: &GpuContext,
	texture: &wgpu::Texture,
	width: u32,
	height: u32,
	pixels: &[u8],
) {
	context.queue.write_texture(
		texture.as_image_copy(),
		pixels,
		wgpu::TexelCopyBufferLayout {
			offset: 0,
			bytes_per_row: Some(width * RGBA_BYTES),
			rows_per_image: Some(height),
		},
		wgpu::Extent3d {
			width,
			height,
			depth_or_array_layers: 1,
		},
	);
}
