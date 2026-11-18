//! A flat world picture put through the compose stage of the vanilla view (final pass, then the aim marker), and the marker's own pictures
//! from the install. Skipped, with a note, when the machine has no Vulkan adapter or no install.
#![allow(dead_code)] // each test file uses some of the helpers

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use pz_entities::{App, Runner};
use pz_render_shared::aim_marker::{
	MarkerDraw, MarkerPicture, MarkerPictures, MarkerSprite, PixelRect, SpriteLook, ring_alpha,
	ring_rectangle,
};
use pz_render_shared::ecs::resources::gpu::{Gpu, PaintDevice, Show, ShowRequest};
use pz_render_shared::ecs::{ComposePlugin, RenderStage};
use pz_render_shared::output::Picture;
use pz_render_shared::rules::RenderRules;
use pz_render_shared::types::canvas_depth::CanvasDepth;
use pz_render_shared::view::canvas_depth_description;
use pz_render_vanilla::{AdapterPreference, GpuContext, VanillaComposePlugin};

pub const WINDOW: (u32, u32) = (1280, 720);
pub const POINTER: (i32, i32) = (900, 299);

static OPENING: Mutex<()> = Mutex::new(());

/// The compose stage on the machine's GPU.
pub struct Compose {
	runner: Runner,
	pub context: GpuContext,
}

impl Compose {
	/// The stage, or `None` (with a note) when there is no adapter.
	pub fn open() -> Option<Compose> {
		let _one_at_a_time = OPENING.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
		let context = match GpuContext::open(AdapterPreference::Automatic) {
			Ok(context) => context,
			Err(e) => {
				eprintln!("skipped: {e}");
				return None;
			}
		};
		let mut app = App::new(&[RenderStage::Compose]);
		app.resources.insert(Gpu {
			device: Some(PaintDevice {
				context: context.clone(),
				painter: None,
			}),
		});
		app.add_plugin(ComposePlugin);
		app.add_plugin(VanillaComposePlugin);
		let runner = app.finish().expect("the plan holds");
		Some(Compose {
			runner,
			context,
		})
	}

	/// The window's picture for a world picture of one colour and this marker.
	pub fn picture(
		&mut self,
		world: [u8; 4],
		marker: Vec<MarkerDraw>,
	) -> Picture {
		let canvas = self.flat_canvas(world);
		self.show(canvas, WINDOW, marker)
	}

	/// The window's picture for a world picture that is `canvas` (its size sets the zoom: the window shows it scaled).
	pub fn show(
		&mut self,
		canvas: (wgpu::Texture, (u32, u32)),
		window: (u32, u32),
		marker: Vec<MarkerDraw>,
	) -> Picture {
		let (texture, size) = canvas;
		let target = self.context.device.create_texture(&wgpu::TextureDescriptor {
			label: Some("window picture"),
			size: wgpu::Extent3d {
				width: window.0,
				height: window.1,
				depth_or_array_layers: 1,
			},
			mip_level_count: 1,
			sample_count: 1,
			dimension: wgpu::TextureDimension::D2,
			format: wgpu::TextureFormat::Rgba8Unorm,
			usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
			view_formats: &[],
		});
		self.runner.resources.read::<ShowRequest>().expect("the compose plugin inserts it").put(
			Show {
				canvas: texture,
				// no body is drawn over these canvases, so nothing reads the depth
				depth: Arc::new(CanvasDepth {
					texture: self.context.device.create_texture(&canvas_depth_description(size)),
					smallest_key: 0,
				}),
				origin: (0, 0),
				picture: size,
				window,
				phase: (0, 0),
				rules: RenderRules::FAITHFUL,
				target: target.clone(),
				polygon: None,
				marker,
				bodies: Vec::new(),
				weather: None,
				season_tint: 0.0,
				outlines: Default::default(),
				zoom: 1.0,
			},
		);
		self.runner.tick();
		self.context.read_texture_rgba(&target, window).expect("the picture is read back")
	}

	/// A canvas of one colour, the size of the window.
	pub fn flat_canvas(
		&self,
		colour: [u8; 4],
	) -> (wgpu::Texture, (u32, u32)) {
		let pixels: Vec<u8> = (0..WINDOW.0 * WINDOW.1).flat_map(|_| colour).collect();
		self.canvas_of(&pixels, WINDOW)
	}

	/// A canvas with these pixels (rows from the top).
	pub fn canvas_of(
		&self,
		rgba: &[u8],
		size: (u32, u32),
	) -> (wgpu::Texture, (u32, u32)) {
		let texture = self.context.device.create_texture(&wgpu::TextureDescriptor {
			label: Some("world canvas"),
			size: wgpu::Extent3d {
				width: size.0,
				height: size.1,
				depth_or_array_layers: 1,
			},
			mip_level_count: 1,
			sample_count: 1,
			dimension: wgpu::TextureDimension::D2,
			format: wgpu::TextureFormat::Rgba8Unorm,
			usage: wgpu::TextureUsages::COPY_SRC | wgpu::TextureUsages::COPY_DST,
			view_formats: &[],
		});
		self.context.queue.write_texture(
			texture.as_image_copy(),
			rgba,
			wgpu::TexelCopyBufferLayout {
				offset: 0,
				bytes_per_row: Some(size.0 * 4),
				rows_per_image: Some(size.1),
			},
			wgpu::Extent3d {
				width: size.0,
				height: size.1,
				depth_or_array_layers: 1,
			},
		);
		(texture, size)
	}
}

/// The oracle install, when this machine has one with the ring picture.
pub fn install() -> Option<PathBuf> {
	let install = pz_core::local_config::oracle_install().ok()?;
	if install.join(MarkerPicture::Ring.install_path()).exists() {
		return Some(install);
	}
	eprintln!("skipped: no install with media/ui/isocursor.png");
	None
}

/// One sprite with its picture from the install.
pub fn draw(
	pictures: &mut MarkerPictures,
	sprite: MarkerSprite,
) -> MarkerDraw {
	let image = pictures.get(sprite.picture).expect("the install has the picture");
	MarkerDraw {
		sprite,
		image,
	}
}

/// The ring at the pointer pair at this zoom and option value.
pub fn ring(
	pictures: &mut MarkerPictures,
	pointer: (i32, i32),
	zoom: f32,
	iso_cursor: u32,
) -> Vec<MarkerDraw> {
	let alpha = ring_alpha(iso_cursor).expect("the option is on");
	vec![draw(
		pictures,
		MarkerSprite {
			picture: MarkerPicture::Ring,
			rect: ring_rectangle(pointer, zoom),
			look: SpriteLook::Inverse {
				alpha,
			},
		},
	)]
}

/// A sprite of a picture the test makes: a `side` by `side` square of one colour.
pub fn solid_sprite(
	rect: PixelRect,
	look: SpriteLook,
	pixel: [u8; 4],
) -> MarkerDraw {
	let side = rect.width as u32;
	let pixels: Vec<u8> = (0..side * rect.height as u32).flat_map(|_| pixel).collect();
	MarkerDraw {
		sprite: MarkerSprite {
			picture: MarkerPicture::Ring,
			rect,
			look,
		},
		image: Arc::new(pz_assets::RgbaImage {
			width: side,
			height: rect.height as u32,
			pixels,
		}),
	}
}

/// The pixel of a picture.
pub fn pixel(
	picture: &Picture,
	x: u32,
	y: u32,
) -> [u8; 3] {
	let at = ((y * picture.width + x) * 4) as usize;
	[picture.rgba[at], picture.rgba[at + 1], picture.rgba[at + 2]]
}

/// The window pixels whose three channels differ between two pictures.
pub fn differing_pixels(
	a: &Picture,
	b: &Picture,
) -> Vec<(u32, u32)> {
	(0..a.height)
		.flat_map(|y| (0..a.width).map(move |x| (x, y)))
		.filter(|&(x, y)| pixel(a, x, y) != pixel(b, x, y))
		.collect()
}
