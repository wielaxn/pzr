//! A highlighted object is drawn in its highlight colour in place of the light of its square (spec render/object-highlight.md OH3, OH9, OH17), on a GPU, with an
//! invented flat sprite of the mean colours of three stock appliance sprites: the pixel the shader makes, after the final pass's colour curve, is the stock's mean
//! pixel (stock runs `ht_tint7`, `HL_tint3.lua`, pictures of the final pass) within 5 of 255, and equals the reference formula of
//! `pz_render_shared::lighting::tinted_pixel`. Skipped, with a note, when the machine has no Vulkan adapter.

#[path = "common/gpu_lock.rs"]
mod gpu_lock;

use pz_render_shared::frame::{Atlas, AtlasEntry, Frame, SpriteQuad, TileDraw};
use pz_render_shared::lighting::{Light, ObjectTint, SpriteLight, tinted_pixel};
use pz_render_shared::projection::PixelRect;
use pz_render_shared::rules::RenderRules;
use pz_render_vanilla::{AdapterPreference, GpuContext, TileRenderer};

const SIZE: u32 = 16;
const SPRITE: u32 = 8;
const MIDDLE: (u32, u32) = (8, 8);
/// How far a drawn channel may be from the stock's mean channel, in 255ths: the largest difference of the 15 pixels measured is 4.4 (red under the bad colour,
/// and blue where the product is near zero), with no constant fitted to them.
const STOCK_TOLERANCE: i32 = 5;
/// How far a drawn channel may be from the reference formula: the sprite and the light are whole bytes.
const FORMULA_TOLERANCE: i32 = 2;

/// The highlight colours the game itself uses: the object option colour, the world item colour, the good and the bad colour, and the default of the flag.
const DEFAULT: [f32; 3] = [0.9, 1.0, 0.0];
const OBJECT_OPTION: [f32; 3] = [0.98, 0.56, 0.11];
const ITEM_OPTION: [f32; 3] = [0.5, 1.0, 1.0];
const GOOD: [f32; 3] = [0.0, 1.0, 0.0];
const BAD: [f32; 3] = [1.0, 0.0, 0.0];

/// The final pass's desaturation, contrast and the grey it turns about, and the luminance weights (F1).
const DESATURATION: f64 = 0.1;
const CONTRAST: f64 = 1.2;
const CONTRAST_GREY: f64 = 0.4;
const LUMINANCE: [f64; 3] = [0.2126, 0.7152, 0.0722];

fn luminance(rgb: [f64; 3]) -> f64 {
	(0..3).map(|c| LUMINANCE[c] * rgb[c]).sum()
}

/// What the final pass makes of a world colour (0 to 1 a channel).
fn colour_curve(rgb: [f64; 3]) -> [f64; 3] {
	let grey = luminance(rgb);
	rgb.map(|c| {
		let desaturated = (1.0 - DESATURATION) * c + DESATURATION * grey;
		(CONTRAST * (desaturated - CONTRAST_GREY) + CONTRAST_GREY).clamp(0.0, 1.0)
	})
}

/// The world colour the final pass turns into `shown` (the inverse of `colour_curve` for a colour it does not clamp).
fn undo_colour_curve(shown: [f64; 3]) -> [f64; 3] {
	let desaturated = shown.map(|c| (c - CONTRAST_GREY) / CONTRAST + CONTRAST_GREY);
	let grey = luminance(desaturated);
	desaturated.map(|c| (c - DESATURATION * grey) / (1.0 - DESATURATION))
}

fn to_bytes(rgb: [f64; 3]) -> [u8; 3] {
	rgb.map(|c| (c * 255.0).round().clamp(0.0, 255.0) as u8)
}

fn through_final_pass(world: [i32; 3]) -> [i32; 3] {
	let shown = colour_curve(world.map(|c| f64::from(c) / 255.0));
	to_bytes(shown).map(i32::from)
}

/// A sprite of the stock: its mean colour as the white tint draws it in the final picture, the light of its square, and the mean pixel the stock drew under each colour.
struct Measured {
	sprite: [u8; 3],
	light: [u8; 3],
	under: [(&'static str, [f32; 3], [u8; 3]); 5],
}

const SPRITES: [Measured; 3] = [
	// a teal fridge on a square of full light
	Measured {
		sprite: [147, 190, 189],
		light: [255, 255, 255],
		under: [
			("default", DEFAULT, [131, 188, 4]),
			("object option", OBJECT_OPTION, [133, 98, 16]),
			("item option", ITEM_OPTION, [74, 188, 187]),
			("good", GOOD, [1, 184, 1]),
			("bad", BAD, [126, 0, 0]),
		],
	},
	// a green fridge on a square of light 0.85
	Measured {
		sprite: [102, 126, 100],
		light: [216, 218, 217],
		under: [
			("default", DEFAULT, [90, 124, 0]),
			("object option", OBJECT_OPTION, [92, 62, 4]),
			("item option", ITEM_OPTION, [48, 124, 98]),
			("good", GOOD, [0, 122, 0]),
			("bad", BAD, [87, 0, 0]),
		],
	},
	// a grey fridge on a square of light 0.79
	Measured {
		sprite: [133, 133, 137],
		light: [200, 200, 201],
		under: [
			("default", DEFAULT, [118, 131, 2]),
			("object option", OBJECT_OPTION, [122, 67, 9]),
			("item option", ITEM_OPTION, [65, 131, 135]),
			("good", GOOD, [1, 127, 0]),
			("bad", BAD, [117, 0, 0]),
		],
	},
];


fn open_context() -> Result<GpuContext, String> {
	crate::gpu_lock::take_the_gpu_for_this_test();
	GpuContext::open(AdapterPreference::Automatic).map_err(|e| e.to_string())
}

fn flat_atlas(colour: [u8; 3]) -> (Atlas, pz_render_shared::frame::AtlasRect) {
	let rgba: Vec<u8> = [colour[0], colour[1], colour[2], 255]
		.iter()
		.copied()
		.cycle()
		.take((SPRITE * SPRITE * 4) as usize)
		.collect();
	let depth = vec![255u8; (SPRITE * SPRITE) as usize];
	let entry = AtlasEntry {
		width: SPRITE,
		height: SPRITE,
		rgba: &rgba,
		depth: Some(&depth),
		drawn_at_zero: &[],
	};
	let (atlas, rects) = Atlas::pack(&[entry]).expect("one small sprite fits");
	(atlas, rects[0])
}

fn frame_of(
	sprite: [u8; 3],
	light: [u8; 3],
	tint: Option<ObjectTint>,
) -> Frame {
	let (atlas, rect) = flat_atlas(sprite);
	let lit = SpriteLight::uniform(Light::new(light[0], light[1], light[2]));
	let quad = SpriteQuad {
		rect: PixelRect {
			left: 4.0,
			top: 4.0,
			width: f64::from(SPRITE),
			height: f64::from(SPRITE),
		},
		atlas: rect,
		frame_rows: (0.0, SPRITE as f32),
		tile_key: 0.0,
		tie_bias_levels: 0.0,
		faint_tie_bias_levels: 0.0,
		single_depth: false,
		flat: false,
		light: tint.map_or(lit, |tint| lit.tinted(tint)),
		alpha: 1.0,
		shift_down_pixels: 0.0,
		bilinear: false,
		tree: None,
	};
	Frame {
		width: SIZE,
		height: SIZE,
		window: (SIZE, SIZE),
		atlas,
		atlas_delta: None,
		later_atlases: Vec::new(),
		rules: RenderRules::FAITHFUL,
		draws: vec![TileDraw {
			tile_id: 1,
			first_in_tile: true,
			level: 0,
			late_pass: false,
			drawn_one_by_one: false,
			lamp_glow: false,
			ground_cover_writes_no_depth: false,
			quad,
		}],
		body_after_draw: None,
		smallest_key: 0,
		tree_mask: None,
		vision_shadow: None,
		square_lights: None,
		weather: None,
	}
}

fn middle_pixel(
	renderer: &TileRenderer,
	frame: &Frame,
) -> [i32; 3] {
	let picture = renderer.render_world_pass(frame).expect("the frame renders");
	let at = ((MIDDLE.1 * picture.width + MIDDLE.0) * 4) as usize;
	[i32::from(picture.rgba[at]), i32::from(picture.rgba[at + 1]), i32::from(picture.rgba[at + 2])]
}

fn within(
	drawn: [i32; 3],
	expected: [i32; 3],
	tolerance: i32,
) -> bool {
	(0..3).all(|channel| (drawn[channel] - expected[channel]).abs() <= tolerance)
}

// ledger: render.objects.highlight.tint.001
#[test]
fn the_colours_the_game_uses_draw_the_stocks_pixel_on_three_stock_sprites() {
	let context = match open_context() {
		Ok(context) => context,
		Err(e) => {
			eprintln!("skipped: {e}");
			return;
		}
	};
	let renderer = TileRenderer::new(&context);
	for measured in &SPRITES {
		for (name, colour, stock) in measured.under {
			let tint = ObjectTint::of_rgba([colour[0], colour[1], colour[2], 1.0]);
			let world_sprite =
				to_bytes(undo_colour_curve(measured.sprite.map(|c| f64::from(c) / 255.0)));
			let drawn = through_final_pass(middle_pixel(
				&renderer,
				&frame_of(world_sprite, measured.light, Some(tint)),
			));
			let stock = stock.map(i32::from);
			assert!(
				within(drawn, stock, STOCK_TOLERANCE),
				"{name} on {:?}: drawn {drawn:?}, the stock's {stock:?}",
				measured.sprite
			);
		}
	}
}

#[test]
fn the_shader_makes_the_reference_formula_for_any_colour_and_strength() {
	let context = match open_context() {
		Ok(context) => context,
		Err(e) => {
			eprintln!("skipped: {e}");
			return;
		}
	};
	let renderer = TileRenderer::new(&context);
	let sprite = [160u8, 120, 70];
	let light = [200u8, 180, 150];
	let colours = [
		[0.2f32, 0.8, 0.4, 1.0],
		[0.7, 0.3, 0.9, 0.5],
		[1.0, 1.0, 1.0, 1.0],
		[0.0, 0.0, 0.0, 0.5],
		[0.9, 0.6, 0.1, 0.25],
	];
	for rgba in colours {
		let tint = ObjectTint::of_rgba(rgba);
		let drawn = middle_pixel(&renderer, &frame_of(sprite, light, Some(tint)));
		let expected = tinted_pixel(
			sprite.map(|c| f32::from(c) / 255.0),
			light.map(|c| f32::from(c) / 255.0),
			tint,
		)
		.map(|c| (c * 255.0).round() as i32);
		assert!(
			within(drawn, expected, FORMULA_TOLERANCE),
			"{rgba:?}: drawn {drawn:?}, the formula's {expected:?}"
		);
	}
}

#[test]
fn a_tint_of_no_strength_and_no_tint_draw_the_lit_sprite() {
	let context = match open_context() {
		Ok(context) => context,
		Err(e) => {
			eprintln!("skipped: {e}");
			return;
		}
	};
	let renderer = TileRenderer::new(&context);
	let (sprite, light) = ([160u8, 120, 70], [200u8, 180, 150]);
	let plain = middle_pixel(&renderer, &frame_of(sprite, light, None));
	let none = middle_pixel(
		&renderer,
		&frame_of(sprite, light, Some(ObjectTint::of_rgba([1.0, 0.0, 0.0, 0.0]))),
	);
	assert_eq!(plain, none);
	assert!(
		within(plain, [125, 85, 41], 2),
		"{plain:?}: 160 * 200 / 255, 120 * 180 / 255, 70 * 150 / 255"
	);
}
