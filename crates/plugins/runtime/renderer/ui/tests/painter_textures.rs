//! The painter with the install's pictures: a pack texture drawn 1:1, larger (nearest) and smaller (linear), and the pixels of a font page
//! (spec/ui/drawing.md D10, D33; spec/ui/textures.md X9). Skipped with a message without the install or a GPU.

use pz_assets::InterfaceTextures;
use pz_render_shared::gpu::{AdapterPreference, GpuContext};
use pz_render_ui::UiScreen;
use pz_ui::{DrawItem, Quad, UiFrame};

const SIZE: (u32, u32) = (200, 120);

fn setup() -> Option<(UiScreen, InterfaceTextures)> {
	let install = pz_core::local_config::oracle_install().ok()?;
	let context = GpuContext::open(AdapterPreference::Automatic).ok()?;
	Some((UiScreen::new(&context, SIZE), InterfaceTextures::read_install(&install)))
}

fn texture_quad(
	textures: &InterfaceTextures,
	name: &str,
	left: f32,
	top: f32,
	width: f32,
	height: f32,
) -> DrawItem {
	let texture = textures.resolve(name).expect("the texture exists");
	let region = texture.region;
	let (u0, v0) = (region.x as f32, region.y as f32);
	let (u1, v1) = ((region.x + region.width) as f32, (region.y + region.height) as f32);
	DrawItem::Quad(Quad {
		corners: [
			[left, top],
			[left + width, top],
			[left + width, top + height],
			[left, top + height],
		],
		uvs: [[u0, v0], [u1, v0], [u1, v1], [u0, v1]],
		colour: [255; 4],
		picture: Some(region.picture),
	})
}

fn lit_pixels(
	picture: &pz_render_shared::output::Picture,
	left: u32,
	top: u32,
	width: u32,
	height: u32,
) -> usize {
	let mut count = 0;
	for y in top..top + height {
		for x in left..left + width {
			let at = ((y * picture.width + x) * 4) as usize;
			if picture.rgba[at..at + 3].iter().any(|v| *v > 30) {
				count += 1;
			}
		}
	}
	count
}

/// D10 and D33: a texture drawn at its own size is sampled 1:1; drawn a pixel smaller (30 for 31, the rotated draw's size) it still shows.
#[test]
fn a_texture_shows_at_its_own_size_and_a_pixel_smaller() {
	let Some((mut screen, textures)) = setup() else {
		eprintln!("skipped: no install or no GPU");
		return;
	};
	let items = vec![
		texture_quad(&textures, "Item_Axe", 10.0, 10.0, 31.0, 31.0),
		texture_quad(&textures, "Item_Axe", 60.0, 10.0, 30.0, 30.0),
		texture_quad(&textures, "Item_Axe", 110.0, 10.0, 62.0, 62.0),
	];
	screen.paint(
		&UiFrame {
			items,
		},
		&textures,
	);
	let picture = screen.read_back().expect("the picture is read back");
	let own = lit_pixels(&picture, 10, 10, 31, 31);
	let smaller = lit_pixels(&picture, 60, 10, 30, 30);
	let larger = lit_pixels(&picture, 110, 10, 62, 62);
	assert!(own > 100, "the 1:1 axe has {own} lit pixels");
	assert!(smaller > 100, "the axe drawn 30 by 30 has {smaller} lit pixels");
	assert!(larger > 4 * own / 2, "the doubled axe has {larger} lit pixels");
}

/// A batch of several quads of one picture draws every one of them, whatever their sizes.
#[test]
fn every_quad_of_a_batch_is_drawn() {
	let Some((mut screen, textures)) = setup() else {
		eprintln!("skipped: no install or no GPU");
		return;
	};
	let items = vec![
		texture_quad(&textures, "Item_Axe", 10.0, 10.0, 64.0, 64.0),
		texture_quad(&textures, "Item_Axe", 80.0, 10.0, 64.0, 64.0),
		texture_quad(&textures, "Item_Axe", 150.0, 10.0, 30.0, 30.0),
		texture_quad(&textures, "Item_Axe", 150.0, 60.0, 31.0, 31.0),
	];
	screen.paint(
		&UiFrame {
			items,
		},
		&textures,
	);
	let picture = screen.read_back().expect("the picture is read back");
	for (left, top, side) in [(10, 10, 64), (80, 10, 64), (150, 10, 30), (150, 60, 31)] {
		assert!(
			lit_pixels(&picture, left, top, side, side) > 100,
			"the quad at {left}, {top} is missing"
		);
	}
}

/// X9: the painter's own one-pixel white picture (the one a quad with no texture samples) stretched over a thin sheared quad (a line) is solid white to
/// the very edge.
#[test]
fn a_stretched_one_pixel_texture_is_solid_to_its_edges() {
	let Some((mut screen, textures)) = setup() else {
		eprintln!("skipped: no install or no GPU");
		return;
	};
	let quad = DrawItem::Quad(Quad {
		corners: [[21.0, 19.0], [121.0, 19.0], [119.0, 21.0], [19.0, 21.0]],
		uvs: [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]],
		colour: [255; 4],
		picture: None,
	});
	screen.paint(
		&UiFrame {
			items: vec![quad],
		},
		&textures,
	);
	let picture = screen.read_back().expect("the picture is read back");
	let red = |x: u32, y: u32| picture.rgba[((y * picture.width + x) * 4) as usize];
	// The oracle's measure (D22): row 19 covers columns 20 to 119 and row 20 columns 19 to 118, all white.
	assert!((20..=119).all(|x| red(x, 19) == 255));
	assert!((19..=118).all(|x| red(x, 20) == 255));
	assert_eq!(red(19, 19), 0);
	assert_eq!(red(120, 19), 0);
}

/// A picture of one colour with a fixed revision: the live picture a playing video stands for.
#[derive(Debug)]
struct SolidLivePicture {
	rgba: [u8; 4],
}

impl pz_assets::LivePicture for SolidLivePicture {
	fn size(&self) -> (u32, u32) {
		(2, 2)
	}

	fn current(&self) -> pz_assets::LivePictureFrame {
		pz_assets::LivePictureFrame {
			revision: 1,
			pixels: std::sync::Arc::new(self.rgba.repeat(4)),
		}
	}
}

fn live_quad(picture: pz_assets::PictureId) -> DrawItem {
	DrawItem::Quad(Quad {
		corners: [[10.0, 10.0], [60.0, 10.0], [60.0, 60.0], [10.0, 60.0]],
		uvs: [[0.0, 0.0], [2.0, 0.0], [2.0, 2.0], [0.0, 2.0]],
		colour: [255; 4],
		picture: Some(picture),
	})
}

/// A Lua world made again (after the tutorial, a game, a reset) has textures of its own whose live picture numbers start over: the video that gets the number of
/// the old world's video is drawn from its own pixels, not from what the painter uploaded for the old one.
#[test]
fn a_live_picture_of_new_textures_is_not_the_old_ones_with_the_same_number() {
	let Some((mut screen, old_textures)) = setup() else {
		eprintln!("skipped: no install or no GPU");
		return;
	};
	let new_textures = setup().expect("the second textures").1;
	let old_number = old_textures.register_live_picture(std::sync::Arc::new(SolidLivePicture {
		rgba: [255, 0, 0, 255],
	}));
	let new_number = new_textures.register_live_picture(std::sync::Arc::new(SolidLivePicture {
		rgba: [0, 0, 255, 255],
	}));
	assert_eq!(old_number, new_number);
	let colour_at_middle = |screen: &mut UiScreen, textures: &InterfaceTextures, number| {
		screen.paint(
			&UiFrame {
				items: vec![live_quad(number)],
			},
			textures,
		);
		let picture = screen.read_back().expect("the picture is read back");
		let at = ((35 * picture.width + 35) * 4) as usize;
		[picture.rgba[at], picture.rgba[at + 1], picture.rgba[at + 2]]
	};
	assert_eq!(colour_at_middle(&mut screen, &old_textures, old_number), [255, 0, 0]);
	assert_eq!(colour_at_middle(&mut screen, &new_textures, new_number), [0, 0, 255]);
}
