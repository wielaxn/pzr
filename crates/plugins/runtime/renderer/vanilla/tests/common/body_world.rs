//! A small world for the tests of the 3D pass: a flat background far behind everything, wall pieces at chosen depths, and a body standing at a
//! chosen place. The frame is the world pass's; the body is drawn over it by `TileRenderer::render_world_pass_with_bodies`.
#![allow(dead_code)] // each test file uses some of the helpers

use std::sync::{Arc, Mutex};

use pz_assets::RgbaImage;
use pz_render_shared::character_model::{
	BodyFootprint, BodyModel, BodyPlacement, BodySex, ModelVertex, NO_HUE, NO_TINT, PosedMesh,
	SkinPalette,
};
use pz_render_shared::frame::{
	AtlasSource, DepthReferences, DepthRules, Frame, PlacedSprite, make_draws, pack_sprites,
	pass_order_of,
};
use pz_render_shared::lighting::SpriteLight;
use pz_render_shared::output::Picture;
use pz_render_shared::projection::{Camera, FollowedPosition, PixelRect};
use pz_render_shared::rules::RenderRules;
use pz_render_shared::sprites::SpriteImage;
use pz_render_shared::types::posed_body::PosedBody;
use pz_render_shared::world::DrawPass;
use pz_render_vanilla::{AdapterPreference, GpuContext, TileRenderer};

pub const WINDOW: (u32, u32) = (240, 300);
/// Where the feet stand in the world, and in the picture.
pub const FEET: (f64, f64) = (10.5, 20.5);
pub const FEET_PIXEL: (f32, f32) = (120.0, 240.0);
pub const RED: [u8; 4] = [255, 0, 0, 255];
pub const GREY: [u8; 4] = [90, 90, 90, 255];
const LEVELS_PER_KEY: f64 = 64.0;

static OPENING: Mutex<()> = Mutex::new(());

/// A renderer on the machine's GPU, or `None` (with a note) when there is no adapter.
pub fn renderer() -> Option<TileRenderer> {
	gpu().map(|(_, renderer)| renderer)
}

/// The machine's GPU and a renderer on it, or `None` (with a note) when there is no adapter.
pub fn gpu() -> Option<(GpuContext, TileRenderer)> {
	let _one_at_a_time = OPENING.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
	match GpuContext::open(AdapterPreference::Automatic) {
		Ok(context) => {
			let renderer = TileRenderer::new(&context);
			Some((context, renderer))
		}
		Err(e) => {
			eprintln!("skipped: {e}");
			None
		}
	}
}

fn camera() -> Camera {
	Camera::following(
		FollowedPosition {
			x: FEET.0,
			y: FEET.1,
			level: 0.0,
		},
		1.0,
		WINDOW.0,
		WINDOW.1,
	)
	.world_picture()
}

/// A flat piece of one colour whose every pixel has the key `FEET key + rel`, `width` by `height` pixels with its bottom on `feet_row` rows
/// below... (its top left is given in picture pixels).
pub fn piece(
	colour: [u8; 4],
	rel: f64,
	rect: (f64, f64, u32, u32),
	pass: DrawPass,
) -> PlacedSprite {
	let key = FEET.0 + FEET.1 + rel;
	let tile_key = key.floor() as i32;
	let levels = ((key - f64::from(tile_key)) * LEVELS_PER_KEY).round() as u32;
	let (width, height) = (rect.2, rect.3);
	let image = Arc::new(SpriteImage {
		name: format!("piece_{rel}_{}_{}", rect.2, rect.3),
		width,
		height,
		offset: (0, 0),
		frame: (width as i32, height as i32),
		rgba: colour.repeat((width * height) as usize),
		depth: Some(vec![(255 - levels) as u8; (width * height) as usize]),
	});
	PlacedSprite {
		image,
		tile: (tile_key - 1, 1, 0),
		first_in_tile: true,
		pass,
		alpha: 1.0,
		lamp_glow: false,
		late_shifted: false,
		rect: PixelRect {
			left: rect.0,
			top: rect.1,
			width: f64::from(width),
			height: f64::from(height),
		},
		light: SpriteLight::FULL,
		tree: None,
		depth_shift_levels: 0.0,
		model_signature: 0,
	}
}

/// The frame of some sprites, and the key its depths are counted from.
pub fn frame_of(sprites: &[PlacedSprite]) -> (Frame, i32) {
	let order = pass_order_of(sprites);
	let ordered: Vec<&PlacedSprite> = order.iter().map(|&at| &sprites[at]).collect();
	let depth_rules = DepthRules::of(&RenderRules::FAITHFUL);
	let packing = pack_sprites(&ordered, &depth_rules, AtlasSource::PerFrame);
	let smallest_key = ordered.iter().map(|s| s.tile.0 + s.tile.1 + 2 * s.tile.2).min().unwrap();
	let references = DepthReferences {
		smallest_key,
		northmost_row: 0,
	};
	let mut frame = make_draws(&ordered, packing, &camera(), WINDOW, &depth_rules, references);
	// the body goes after the ordinary sprites, before the late pass, as the footprint of a body would put it
	frame.body_after_draw = Some(frame.draws.iter().take_while(|draw| !draw.late_pass).count());
	(frame, smallest_key)
}

/// The grey background that covers the whole picture, 50 keys behind the feet.
pub fn background() -> PlacedSprite {
	piece(GREY, -50.0, (0.0, 0.0, WINDOW.0, WINDOW.1), DrawPass::Ordinary)
}

pub fn placement(angle: f32) -> BodyPlacement {
	BodyPlacement {
		feet_pixel: FEET_PIXEL,
		feet_key: FEET.0 + FEET.1,
		angle,
		sex: BodySex::Male,
		origin: (0, 0),
	}
}

pub fn posed(
	model: &Arc<BodyModel>,
	palette: SkinPalette,
	placement: BodyPlacement,
) -> PosedBody {
	posed_meshes(
		vec![PosedMesh {
			model: model.clone(),
			palette: Arc::new(palette),
			tint: NO_TINT,
			hue: NO_HUE,
		}],
		placement,
	)
}

/// A body of several meshes, drawn in the order given.
pub fn posed_meshes(
	meshes: Vec<PosedMesh>,
	placement: BodyPlacement,
) -> PosedBody {
	PosedBody {
		meshes,
		placement,
		footprint: BodyFootprint {
			image: Arc::new(SpriteImage {
				name: "unused".to_owned(),
				width: 1,
				height: 1,
				offset: (0, 0),
				frame: (1, 1),
				rgba: vec![0; 4],
				depth: None,
			}),
			extent: pz_render_shared::character_model::FootprintExtent {
				half_width: 118,
				above_feet: 140,
				below_feet: 60,
			},
		},
		own_tile: (10, 20, 0),
		shadow: None,
		signature: 1,
	}
}

/// The picture of a body over some sprites.
pub fn draw(
	renderer: &TileRenderer,
	sprites: &[PlacedSprite],
	bodies: &[PosedBody],
) -> Picture {
	let (frame, smallest_key) = frame_of(sprites);
	renderer.render_world_pass_with_bodies(&frame, bodies, smallest_key).expect("the frame renders")
}

/// The colour of a pixel.
pub fn pixel(
	picture: &Picture,
	column: u32,
	row: u32,
) -> [u8; 3] {
	let at = ((row * picture.width + column) * 4) as usize;
	[picture.rgba[at], picture.rgba[at + 1], picture.rgba[at + 2]]
}

/// The box of the pixels that are neither the background grey nor `also_not`: (left, top, right, bottom), `None` when there are none.
pub fn drawn_box(
	picture: &Picture,
	also_not: Option<[u8; 3]>,
) -> Option<(u32, u32, u32, u32)> {
	let mut found: Option<(u32, u32, u32, u32)> = None;
	for row in 0..picture.height {
		for column in 0..picture.width {
			let colour = pixel(picture, column, row);
			if colour == [GREY[0], GREY[1], GREY[2]] || Some(colour) == also_not {
				continue;
			}
			found = Some(match found {
				None => (column, row, column, row),
				Some((l, t, r, b)) => (l.min(column), t.min(row), r.max(column), b.max(row)),
			});
		}
	}
	found
}

/// A flat upright strip of two triangles on two bones: mesh x from -0.25 to 0.25, height 0 to 1, z 0, wound as the stock's triangles are.
/// The lower pair of vertices follows bone 0, the upper pair bone 1; the texture is one opaque colour.
pub fn strip(colour: [u8; 4]) -> Arc<BodyModel> {
	let vertex = |x: f32, y: f32, bone: u32, u: f32, v: f32| ModelVertex {
		position: [x, y, 0.0],
		normal: [0.0, 0.0, 1.0],
		uv: [u, v],
		bones: [bone, 0, 0, 0],
		weights: [1.0, 0.0, 0.0, 0.0],
	};
	Arc::new(BodyModel {
		sex: BodySex::Male,
		vertices: vec![
			vertex(-0.25, 0.0, 0, 0.0, 1.0),
			vertex(0.25, 0.0, 0, 1.0, 1.0),
			vertex(-0.25, 1.0, 1, 0.0, 0.0),
			vertex(0.25, 1.0, 1, 1.0, 0.0),
		],
		indices: STRIP_INDICES.to_vec(),
		texture: RgbaImage {
			width: 2,
			height: 2,
			pixels: colour.repeat(4),
		},
		bone_names: vec!["lower".to_owned(), "upper".to_owned()],
		bone_offsets: vec![
			pz_render_shared::character_model::SkinPalette::identity(1).matrices[0];
			2
		],
	})
}

/// The triangles of the strip, wound as the stock's are (clockwise seen from the front of the mesh).
pub const STRIP_INDICES: [u32; 6] = [0, 2, 1, 1, 2, 3];
