//! The weather laid over the part of a held canvas a window shows (task W5L, `spec/render/weather-draw.md` WD1 to WD8): rain lightens the picture, the row
//! fog is hidden by a sprite of the canvas that stands nearer than the row (the canvas's depth is read from the part's origin), the indoors mask keeps the
//! rain off its pixels, a clear weather changes nothing, and a layer that runs by the time of the passes shows the weather coming.
//! Invented sprites for the world; the weather pictures are the install's. Skipped, with a note, when the machine has no Vulkan adapter or no install.

#![recursion_limit = "256"]

#[path = "common/gpu_lock.rs"]
mod gpu_lock;

mod common;

use std::sync::Arc;
use std::time::Duration;

use common::body_world::*;
use pz_core::local_config::oracle_install;
use pz_render_shared::ecs::resources::gpu::Show;
use pz_render_shared::output::Picture;
use pz_render_shared::rules::RenderRules;
use pz_render_shared::types::canvas_depth::CanvasDepth;
use pz_render_shared::types::canvas_textures::CanvasTextures;
use pz_render_shared::view::{CANVAS_FORMAT, WorldPainter, make_canvas_textures};
use pz_render_shared::weather::{
	FogRect, LayerRun, LiveWeather, PartOfCanvas, WeatherChannels, WeatherFrame, WeatherMask,
	WeatherOptions, WeatherTextures, WeatherView, WorldFacts,
};
use pz_render_shared::world::DrawPass;
use pz_render_vanilla::TileRenderer;

/// The piece that stands in front of the fog: it covers this rectangle of the picture, a few keys nearer than the fog's rows.
const NEAR_PIECE: (f64, f64, u32, u32) = (20.0, 20.0, 80, 80);
/// Keys behind the feet where the fog's row lies: between the background (50 behind) and the near piece (2 in front).
const FOG_ROW_KEYS_FROM_THE_FIRST: f32 = 30.0;
/// How many pixels of the 240 by 300 picture rain must lighten at least.
const RAIN_LIGHTENS_AT_LEAST: usize = 150;
const SETTLED_SEED: u64 = 11;
/// The columns at the mask's edge the final pass's filter reaches into.
const EDGE_COLUMNS: u32 = 2;

struct Setup {
	renderer: TileRenderer,
	context: pz_render_vanilla::GpuContext,
	textures: Arc<WeatherTextures>,
}

fn setup() -> Option<Setup> {
	let install = match oracle_install() {
		Ok(install) => install,
		Err(_) => {
			eprintln!("skipped: no install");
			return None;
		}
	};
	let textures = match WeatherTextures::load(&install) {
		Ok(textures) => Arc::new(textures),
		Err(e) => {
			eprintln!("skipped: the weather pictures are not in the install: {e}");
			return None;
		}
	};
	let (context, renderer) = gpu()?;
	Some(Setup {
		renderer,
		context,
		textures,
	})
}

fn near_piece() -> pz_render_shared::frame::PlacedSprite {
	piece([200, 60, 60, 255], 2.0, NEAR_PIECE, DrawPass::Ordinary)
}

/// A weather frame as the window lays it: the facts of a canvas (given) under the channels of the frame, run by the layer of the window.
fn frame_of_weather(
	setup: &Setup,
	channels: WeatherChannels,
	run: LayerRun,
	world: WorldFacts,
) -> Arc<WeatherFrame> {
	let options = WeatherOptions::DEFAULT;
	let canvas_frame = WeatherFrame {
		channels: WeatherChannels::CLEAR,
		options,
		view: WeatherView::new(WINDOW, 1.0),
		run: LayerRun::Live,
		textures: setup.textures.clone(),
		world,
	};
	let part = PartOfCanvas {
		origin: (0, 0),
		picture: WINDOW,
		camera_offset: (0.0, 0.0),
		zoom: 1.0,
	};
	let mut frame = canvas_frame.over_part(
		&LiveWeather {
			channels,
			options,
		},
		&part,
	);
	frame.run = run;
	Arc::new(frame)
}

/// The window's picture of the canvas of `sprites` with `weather` laid over it.
fn shown(
	setup: &Setup,
	sprites: &[pz_render_shared::frame::PlacedSprite],
	weather: Option<Arc<WeatherFrame>>,
) -> Picture {
	shown_several(setup, sprites, std::iter::once(weather)).pop().expect("one picture")
}

/// The pictures of the same canvas shown once for each weather, in order, through one renderer (so a layer of the window keeps its particles).
fn shown_several(
	setup: &Setup,
	sprites: &[pz_render_shared::frame::PlacedSprite],
	weathers: impl Iterator<Item = Option<Arc<WeatherFrame>>>,
) -> Vec<Picture> {
	let (frame, smallest_key) = frame_of(sprites);
	let (colour, depth) = make_canvas_textures(&setup.context.device, (frame.width, frame.height));
	setup
		.renderer
		.paint(
			&frame,
			CanvasTextures {
				colour: &colour,
				depth: &depth,
			},
		)
		.expect("the canvas is painted");
	let depth = Arc::new(CanvasDepth {
		texture: depth,
		smallest_key,
	});
	let target = setup.context.device.create_texture(&wgpu::TextureDescriptor {
		label: Some("window picture"),
		size: wgpu::Extent3d {
			width: WINDOW.0,
			height: WINDOW.1,
			depth_or_array_layers: 1,
		},
		mip_level_count: 1,
		sample_count: 1,
		dimension: wgpu::TextureDimension::D2,
		format: CANVAS_FORMAT,
		usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
		view_formats: &[],
	});
	weathers
		.map(|weather| {
			setup.renderer.show(&Show {
				canvas: colour.clone(),
				depth: depth.clone(),
				origin: (0, 0),
				picture: WINDOW,
				window: WINDOW,
				phase: (0, 0),
				rules: RenderRules::FAITHFUL,
				target: target.clone(),
				polygon: None,
				marker: Vec::new(),
				bodies: Vec::new(),
				weather,
				season_tint: 0.0,
				outlines: Default::default(),
				zoom: 1.0,
			});
			setup.context.read_texture_rgba(&target, WINDOW).expect("the picture is read back")
		})
		.collect()
}

fn grey_of(
	picture: &Picture,
	column: u32,
	row: u32,
) -> i32 {
	pixel(picture, column, row).iter().map(|&c| i32::from(c)).sum::<i32>() / 3
}

/// How many pixels are lighter in `after` than in `before` by more than a few levels.
fn lightened(
	before: &Picture,
	after: &Picture,
) -> usize {
	(0..WINDOW.1)
		.flat_map(|row| (0..WINDOW.0).map(move |column| (column, row)))
		.filter(|&(column, row)| grey_of(after, column, row) > grey_of(before, column, row) + 4)
		.count()
}

fn changed(
	before: &Picture,
	after: &Picture,
) -> usize {
	(0..WINDOW.1)
		.flat_map(|row| (0..WINDOW.0).map(move |column| (column, row)))
		.filter(|&(column, row)| pixel(after, column, row) != pixel(before, column, row))
		.count()
}

fn rain() -> WeatherChannels {
	WeatherChannels {
		precipitation: 0.8,
		..WeatherChannels::CLEAR
	}
}

#[test]
fn a_clear_weather_changes_nothing_and_rain_lightens_the_picture() {
	let Some(setup) = setup() else {
		return;
	};
	let sprites = [background()];
	let plain = shown(&setup, &sprites, None);
	let clear = shown(
		&setup,
		&sprites,
		Some(frame_of_weather(
			&setup,
			WeatherChannels::CLEAR,
			LayerRun::Steady {
				seed: SETTLED_SEED,
			},
			WorldFacts::default(),
		)),
	);
	assert_eq!(changed(&plain, &clear), 0, "clear weather draws nothing");
	let rainy = shown(
		&setup,
		&sprites,
		Some(frame_of_weather(
			&setup,
			rain(),
			LayerRun::Steady {
				seed: SETTLED_SEED,
			},
			WorldFacts::default(),
		)),
	);
	let lighter = lightened(&plain, &rainy);
	assert!(lighter >= RAIN_LIGHTENS_AT_LEAST, "rain lightens {lighter} pixels");
}

#[test]
fn a_layer_that_runs_by_the_time_of_the_passes_brings_the_rain_in() {
	let Some(setup) = setup() else {
		return;
	};
	let sprites = [background()];
	let plain = shown(&setup, &sprites, None);
	let weather = frame_of_weather(&setup, rain(), LayerRun::Live, WorldFacts::default());
	// each pass steps the layer by the time since the one before: the first shows nothing yet, the later ones more
	let mut pictures = Vec::new();
	for _ in 0..8 {
		std::thread::sleep(Duration::from_millis(250));
		pictures.extend(shown_several(&setup, &sprites, std::iter::once(Some(weather.clone()))));
	}
	let lighter: Vec<usize> = pictures.iter().map(|picture| lightened(&plain, picture)).collect();
	assert!(lighter.last() > lighter.first(), "the rain gets denser: {lighter:?}");
	assert!(*lighter.last().unwrap() > 0, "the rain shows after two seconds: {lighter:?}");
}

#[test]
fn the_mask_keeps_the_rain_off_the_players_building() {
	let Some(setup) = setup() else {
		return;
	};
	let sprites = [background()];
	let covered_columns = WINDOW.0 / 2;
	let mut coverage = vec![0u8; (WINDOW.0 * WINDOW.1) as usize];
	for row in 0..WINDOW.1 {
		for column in 0..covered_columns {
			coverage[(row * WINDOW.0 + column) as usize] = 255;
		}
	}
	let mask = Arc::new(WeatherMask {
		width: WINDOW.0,
		height: WINDOW.1,
		coverage,
	});
	let world = WorldFacts {
		mask: Some(mask),
		..WorldFacts::default()
	};
	let plain = shown(&setup, &sprites, None);
	let rainy = shown(
		&setup,
		&sprites,
		Some(frame_of_weather(
			&setup,
			rain(),
			LayerRun::Steady {
				seed: SETTLED_SEED,
			},
			world,
		)),
	);
	let in_half = |from: u32, to: u32| -> usize {
		(0..WINDOW.1)
			.flat_map(|row| (from..to).map(move |column| (column, row)))
			.filter(|&(column, row)| pixel(&plain, column, row) != pixel(&rainy, column, row))
			.count()
	};
	assert_eq!(
		in_half(0, covered_columns - EDGE_COLUMNS),
		0,
		"no rain over the masked half (but the columns at its edge, which the final pass softens into)"
	);
	assert!(in_half(covered_columns, WINDOW.0) > RAIN_LIGHTENS_AT_LEAST);
}

/// One rectangle of fog over the whole picture, at the depth of a row between the background and the near piece.
fn fog_over_everything() -> WorldFacts {
	WorldFacts {
		fog_rects: vec![FogRect {
			left: 0.0,
			top: 0.0,
			width: WINDOW.0 as f32,
			height: WINDOW.1 as f32,
			row_offset: 0.2,
			depth_key: FOG_ROW_KEYS_FROM_THE_FIRST,
			layer_alpha: 1.0,
		}],
		..WorldFacts::default()
	}
}

#[test]
fn the_fog_is_hidden_by_a_sprite_of_the_canvas_that_stands_nearer_than_its_row() {
	let Some(setup) = setup() else {
		return;
	};
	let sprites = [background(), near_piece()];
	let plain = shown(&setup, &sprites, None);
	let foggy = shown(
		&setup,
		&sprites,
		Some(frame_of_weather(
			&setup,
			WeatherChannels {
				fog: 0.9,
				..WeatherChannels::CLEAR
			},
			LayerRun::Steady {
				seed: SETTLED_SEED,
			},
			fog_over_everything(),
		)),
	);
	let (left, top, width, height) = (
		NEAR_PIECE.0 as u32 + 4,
		NEAR_PIECE.1 as u32 + 4,
		NEAR_PIECE.2 - 8,
		NEAR_PIECE.3 - 8,
	);
	let in_piece = (top..top + height)
		.flat_map(|row| (left..left + width).map(move |column| (column, row)))
		.filter(|&(column, row)| pixel(&plain, column, row) != pixel(&foggy, column, row))
		.count();
	assert_eq!(in_piece, 0, "the nearer piece stays in front of the fog");
	let outside = lightened(&plain, &foggy);
	assert!(outside > 1000, "the fog paints the background: {outside} pixels lighter");
}
