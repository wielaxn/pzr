//! The played character (3D body or capsule) on the real map: pictures of a place of the world with the character standing at chosen positions, drawn
//! through the same systems as the client (the canvas path, the 3D pass between the sprites), the world picture read back.
//!
//! `cargo run --release -p pz-render-vanilla --example body_on_map -- --out DIR [--at X,Y[,L]]... [--facing S] [--profile P] [--set slug=bool]... [--size WxH] [--crop WxH]`
//! One PNG per position: `DIR/at_X_Y.png`, cropped around the feet when `--crop` is given. Position coordinates are world squares with fractions.

use std::sync::{Arc, RwLock};

use pz_core::local_config::{oracle_install, repo_root};
use pz_render_shared::ecs::SharedWorld;
use pz_render_shared::ecs::resources::gpu::Show;
use pz_render_shared::gpu::{AdapterPreference, GpuContext};
use pz_render_shared::output::Picture;
use pz_render_shared::projection::FollowedPosition;
use pz_render_shared::rules::RenderRules;
use pz_render_shared::scene::Facing;
use pz_render_shared::view::{Lighting, ViewDescription};
use pz_render_shared::world::{ErosionSetup, WorldLoad, WorldMap, WorldSeed, open_world};
use pz_render_vanilla::create_frame_maker;

fn parse_pair(text: &str) -> (u32, u32) {
	let (a, b) = text.split_once('x').expect("WxH");
	(a.parse().expect("width"), b.parse().expect("height"))
}

fn read_back(
	context: &GpuContext,
	texture: &wgpu::Texture,
	(width, height): (u32, u32),
) -> Picture {
	let row = (width * 4).div_ceil(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT)
		* wgpu::COPY_BYTES_PER_ROW_ALIGNMENT;
	let buffer = context.device.create_buffer(&wgpu::BufferDescriptor {
		label: Some("readback"),
		size: u64::from(row * height),
		usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
		mapped_at_creation: false,
	});
	let mut encoder = context.device.create_command_encoder(&Default::default());
	encoder.copy_texture_to_buffer(
		texture.as_image_copy(),
		wgpu::TexelCopyBufferInfo {
			buffer: &buffer,
			layout: wgpu::TexelCopyBufferLayout {
				offset: 0,
				bytes_per_row: Some(row),
				rows_per_image: Some(height),
			},
		},
		wgpu::Extent3d {
			width,
			height,
			depth_or_array_layers: 1,
		},
	);
	context.queue.submit([encoder.finish()]);
	let slice = buffer.slice(..);
	slice.map_async(wgpu::MapMode::Read, |_| {});
	context
		.device
		.poll(wgpu::PollType::Wait {
			submission_index: None,
			timeout: None,
		})
		.expect("the GPU finishes");
	let mapped = slice.get_mapped_range().expect("mapped");
	let mut rgba = Vec::new();
	for r in 0..height as usize {
		rgba.extend_from_slice(&mapped[r * row as usize..r * row as usize + (width * 4) as usize]);
	}
	Picture {
		width,
		height,
		rgba,
	}
}

fn crop(
	picture: &Picture,
	centre: (u32, u32),
	(w, h): (u32, u32),
) -> Picture {
	let left = centre.0.saturating_sub(w / 2).min(picture.width - w);
	let top = centre.1.saturating_sub(h * 2 / 3).min(picture.height - h);
	let mut rgba = Vec::new();
	for row in top..top + h {
		let start = ((row * picture.width + left) * 4) as usize;
		rgba.extend_from_slice(&picture.rgba[start..start + (w * 4) as usize]);
	}
	Picture {
		width: w,
		height: h,
		rgba,
	}
}

fn main() {
	let mut out = repo_root().join(".local/renders/body3d/map");
	let mut at: Vec<(f64, f64, f64)> = Vec::new();
	let mut facing = Facing::South;
	let mut profile = "faithful-cosmetic".to_owned();
	let mut sets: Vec<String> = Vec::new();
	let mut size = (1280, 720);
	let mut crop_size = None;
	let mut zoom = 1.0;
	let mut shown = false;
	let mut args = std::env::args().skip(1);
	while let Some(flag) = args.next() {
		let value = args.next().expect("every option has a value");
		match flag.as_str() {
			"--out" => out = value.into(),
			"--at" => {
				let parts: Vec<f64> =
					value.split(',').map(|p| p.parse().expect("a number")).collect();
				at.push((parts[0], parts[1], parts.get(2).copied().unwrap_or(0.0)));
			}
			"--facing" => facing = Facing::parse(&value).expect("N NE E SE S SW W NW"),
			"--profile" => profile = value,
			"--set" => sets.push(value),
			"--size" => size = parse_pair(&value),
			"--zoom" => zoom = value.parse().expect("a number"),
			"--shown" => shown = value == "true",
			"--crop" => crop_size = Some(parse_pair(&value)),
			other => panic!("unknown option {other}"),
		}
	}
	std::fs::create_dir_all(&out).expect("the output folder");
	let context = GpuContext::open(AdapterPreference::Automatic).expect("a GPU");
	let install = oracle_install().expect("an install");
	let rules = RenderRules::for_profile(&profile, &sets).expect("the profile");
	let painter = pz_render_vanilla::create_painter(&context);
	let mut maker = create_frame_maker(&install);
	maker.set_rules(rules);
	maker.give_gpu(context.clone(), None);
	let map = open_world(&install, &ErosionSetup::default_in(&repo_root()), WorldSeed::default())
		.expect("the world");
	let map = Arc::new(RwLock::new(map));
	let world: SharedWorld = map.clone();
	for (x, y, level) in at {
		let place = FollowedPosition {
			x,
			y,
			level,
		};
		let view = ViewDescription {
			player: 0,
			camera: place,
			facing,
			zoom,
			target_size: size,
			lighting: Lighting::Off,
			character_place: Some(place),
			pose_serial: 0,
			flagged: None,
		};
		for chunk in view.areas_needed() {
			map.write().expect("the only holder").ensure_area(chunk);
		}
		let (exact, _) = maker.check_canvas(&view, &world).expect("the exact picture");
		let painted = maker
			.paint_canvas(&view, exact.window, &world, &exact)
			.expect("the canvas draws")
			.expect("the canvas stands in for the picture");
		let mut picture = if shown {
			// the window's picture: the world picture through the final pass, as the client shows it
			let target = context.device.create_texture(&wgpu::TextureDescriptor {
				label: Some("shown"),
				size: wgpu::Extent3d {
					width: size.0,
					height: size.1,
					depth_or_array_layers: 1,
				},
				mip_level_count: 1,
				sample_count: 1,
				dimension: wgpu::TextureDimension::D2,
				format: wgpu::TextureFormat::Rgba8Unorm,
				usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
				view_formats: &[],
			});
			painter.show(&Show {
				canvas: painted.canvas.texture.clone(),
				depth: painted.canvas.depth.clone(),
				origin: (0, 0),
				picture: ((f64::from(size.0) * zoom) as u32, (f64::from(size.1) * zoom) as u32),
				window: size,
				phase: (0, 0),
				rules: maker.rules(),
				target: target.clone(),
				polygon: None,
				marker: Vec::new(),
				bodies: Vec::new(),
				weather: None,
				season_tint: 0.0,
				outlines: Default::default(),
				zoom: 1.0,
			});
			read_back(&context, &target, size)
		} else {
			read_back(
				&context,
				&painted.canvas.texture,
				((f64::from(size.0) * zoom) as u32, (f64::from(size.1) * zoom) as u32),
			)
		};
		if let Some(crop_size) = crop_size {
			picture = crop(&picture, (size.0 / 2, size.1 / 2 + 56), crop_size);
		}
		let path = out.join(format!("at_{x}_{y}_z{zoom}.png"));
		std::fs::write(&path, picture.to_png().expect("a PNG")).expect("the file");
		println!("{}", path.display());
	}
	let _: Option<WorldMap> = None;
}
