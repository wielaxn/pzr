//! The main menu of the shipped interface Lua, rendered without a window: the host boots to the menu, runs frames, and the painter draws the
//! last frame's draw list onto a picture (interface step U2). Skipped with a message when the install, the API list or a GPU is missing.
//!
//! `PZR_MENU_OUT` names a folder to write the pictures to as PNG (`menu_<width>x<height>.png`); the test checks the picture has the menu's own
//! background and some light text without comparing it to a recorded picture (that comparison is the harness `ui_draw`).

use std::path::PathBuf;

use pz_client::menu::lua_menu::{LuaMenu, MenuOptions};
use pz_core::local_config::{oracle_install, repo_root};
use pz_render_shared::gpu::{AdapterPreference, GpuContext};
use pz_render_ui::UiPainter;
use pz_render_window::menu_window::MenuFrames;

/// The frames the menu runs before the picture is taken: its animations (the logo fade, the buttons) settle.
const SETTLE_FRAMES: u32 = 90;
/// The time between two frames in milliseconds (60 frames a second).
const FRAME_MS: f64 = 1000.0 / 60.0;
const SIZES: [(u32, u32); 2] = [(1280, 720), (1920, 1080)];
const OUT_VARIABLE: &str = "PZR_MENU_OUT";

fn surface_list_exists() -> bool {
	repo_root().join(".local/lua-api/surface.txt").is_file()
}

#[test]
fn the_main_menu_paints_to_a_picture() {
	let Ok(install) = oracle_install() else {
		eprintln!("skipped: no install in .local/config.toml");
		return;
	};
	if !surface_list_exists() {
		eprintln!("skipped: no .local/lua-api/surface.txt");
		return;
	}
	let Ok(context) = GpuContext::open(AdapterPreference::Automatic) else {
		eprintln!("skipped: no GPU adapter");
		return;
	};
	let out = std::env::var(OUT_VARIABLE).ok().map(PathBuf::from);
	for size in SIZES {
		let mut menu = LuaMenu::boot(&install, size, &MenuOptions::default())
			.expect("the client Lua boots to the menu");
		let mut frame = pz_render_ui::UiFrame::default();
		for step in 1..=SETTLE_FRAMES {
			frame = menu.frame(f64::from(step) * FRAME_MS, size).expect("a menu frame runs");
		}
		assert!(
			menu.callback_errors().is_empty(),
			"Lua callback errors: {:?}",
			menu.callback_errors()
		);
		assert!(frame.quad_count() > 100, "the menu drew only {} quads", frame.quad_count());
		let mut painter = UiPainter::new(&context);
		let textures = menu.textures();
		let picture = painter
			.paint_to_picture(&frame, &textures, size, [0.0, 0.0, 0.0, 1.0])
			.expect("the picture is read back");
		let lit = picture
			.rgba
			.as_chunks::<4>()
			.0
			.iter()
			.filter(|p| p[0] > 200 && p[1] > 200 && p[2] > 200)
			.count();
		assert!(lit > 100, "no light pixels at {size:?}: the text is missing");
		if let Some(folder) = &out {
			std::fs::create_dir_all(folder).expect("the output folder");
			let png = picture.to_png().expect("the picture encodes");
			std::fs::write(folder.join(format!("menu_{}x{}.png", size.0, size.1)), png)
				.expect("the picture is written");
		}
	}
}

/// The title screen plays its video: the picture behind the interface (what the window draws first) is not black and it changes as the video plays.
/// A video that is decoded but never reaches the screen (a picture number the painter takes for another kind of picture) fails this.
const VIDEO_SIZE: (u32, u32) = (1280, 720);
const VIDEO_FIRST_PICTURE_FRAME: u32 = 30;
const VIDEO_SECOND_PICTURE_FRAME: u32 = 150;
/// The mean of the three colour channels over the picture, out of 255, below which the picture counts as black (the title video's mean is about 40).
const VIDEO_MIN_MEAN: f64 = 8.0;
/// The mean absolute difference per channel between two pictures 2 seconds apart, out of 255, under which the video counts as standing still.
const VIDEO_MIN_CHANGE: f64 = 0.5;

fn mean_channel(picture: &pz_render_shared::output::Picture) -> f64 {
	let total: u64 = picture.rgba.as_chunks::<4>().0.iter().map(|p| u64::from(p[0]) + u64::from(p[1]) + u64::from(p[2])).sum();
	total as f64 / (picture.rgba.len() / 4) as f64 / 3.0
}

fn mean_change(
	first: &pz_render_shared::output::Picture,
	second: &pz_render_shared::output::Picture,
) -> f64 {
	let total: u64 = first.rgba.iter().zip(&second.rgba).map(|(a, b)| u64::from(a.abs_diff(*b))).sum();
	total as f64 / first.rgba.len() as f64
}

#[test]
fn the_title_video_draws_pictures_that_change() {
	let Ok(install) = oracle_install() else {
		eprintln!("skipped: no install in .local/config.toml");
		return;
	};
	if !surface_list_exists() {
		eprintln!("skipped: no .local/lua-api/surface.txt");
		return;
	}
	if !pz_video::library_path(&install).is_file() {
		eprintln!("skipped: the install has no Bink runtime");
		return;
	}
	let Ok(context) = GpuContext::open(AdapterPreference::Automatic) else {
		eprintln!("skipped: no GPU adapter");
		return;
	};
	let mut menu = LuaMenu::boot(&install, VIDEO_SIZE, &MenuOptions::default())
		.expect("the client Lua boots to the menu");
	let mut painter = UiPainter::new(&context);
	let mut pictures = Vec::new();
	for step in 1..=VIDEO_SECOND_PICTURE_FRAME {
		menu.frame(f64::from(step) * FRAME_MS, VIDEO_SIZE).expect("a menu frame runs");
		menu.host().settle_video();
		let behind = menu.background().expect("the menu has a background");
		if step == VIDEO_FIRST_PICTURE_FRAME || step == VIDEO_SECOND_PICTURE_FRAME {
			let textures = menu.textures();
			pictures.push(
				painter
					.paint_to_picture(&behind, &textures, VIDEO_SIZE, [0.0, 0.0, 0.0, 1.0])
					.expect("the picture is read back"),
			);
		}
	}
	let (first, second) = (&pictures[0], &pictures[1]);
	assert!(mean_channel(first) > VIDEO_MIN_MEAN, "the title video draws nothing: mean {}", mean_channel(first));
	assert!(
		mean_change(first, second) > VIDEO_MIN_CHANGE,
		"the title video stands still: change {}",
		mean_change(first, second)
	);
}

/// The new game screen plays its preview video in the top part of the screen (at 1280x720 the stock places it at 67, 26, 1145 wide, 396 high, spec/ui/video.md
/// VD15): the interface's own picture in the middle of that part (the title video is drawn behind the list, not in it) is not black and it changes as the video
/// plays, at the window sizes a player uses.
const PREVIEW_SIZES: [(u32, u32); 3] = [(1280, 720), (1920, 1080), (2560, 1440)];
const PREVIEW_FIRST_PICTURE_FRAME: u32 = 60;
const PREVIEW_SECOND_PICTURE_FRAME: u32 = 180;
const OPEN_NEW_GAME_SCREEN: &str = r#"
local main = MainScreen.instance
ActiveMods.getById("currentGame"):copyFrom(ActiveMods.getById("default"))
main.soloScreen:setVisible(true)
"#;

/// The middle of the part of the screen the preview covers: from a tenth to nine tenths of the width, from a tenth to a half of the height.
fn preview_pixels(
	picture: &pz_render_shared::output::Picture,
	(width, height): (u32, u32),
) -> Vec<u8> {
	let (width, height) = (width as usize, height as usize);
	let mut pixels = Vec::new();
	for row in height / 10..height / 2 {
		let start = (row * width + width / 10) * 4;
		pixels.extend_from_slice(&picture.rgba[start..start + width * 8 / 10 * 4]);
	}
	pixels
}

fn mean_of(pixels: &[u8]) -> f64 {
	let total: u64 = pixels.as_chunks::<4>().0.iter().map(|p| u64::from(p[0]) + u64::from(p[1]) + u64::from(p[2])).sum();
	total as f64 / (pixels.len() / 4) as f64 / 3.0
}

#[test]
fn the_new_game_preview_video_draws_pictures_that_change() {
	let Ok(install) = oracle_install() else {
		eprintln!("skipped: no install in .local/config.toml");
		return;
	};
	if !surface_list_exists() {
		eprintln!("skipped: no .local/lua-api/surface.txt");
		return;
	}
	if !pz_video::library_path(&install).is_file() {
		eprintln!("skipped: the install has no Bink runtime");
		return;
	}
	let Ok(context) = GpuContext::open(AdapterPreference::Automatic) else {
		eprintln!("skipped: no GPU adapter");
		return;
	};
	for size in PREVIEW_SIZES {
		let mut menu = LuaMenu::boot(&install, size, &MenuOptions::default())
			.expect("the client Lua boots to the menu");
		let mut painter = UiPainter::new(&context);
		menu.host().lua().exec(OPEN_NEW_GAME_SCREEN, "=preview").expect("the screen opens");
		let mut regions = Vec::new();
		for step in 1..=PREVIEW_SECOND_PICTURE_FRAME {
			let frame = menu.frame(f64::from(step) * FRAME_MS, size).expect("a menu frame runs");
			menu.host().settle_video();
			if step == PREVIEW_FIRST_PICTURE_FRAME || step == PREVIEW_SECOND_PICTURE_FRAME {
				let textures = menu.textures();
				let picture = painter
					.paint_to_picture(&frame, &textures, size, [0.0, 0.0, 0.0, 1.0])
					.expect("the picture is read back");
				regions.push(preview_pixels(&picture, size));
			}
		}
		let change: f64 =
			regions[0].iter().zip(&regions[1]).map(|(a, b)| f64::from(a.abs_diff(*b))).sum::<f64>() / regions[0].len() as f64;
		assert!(mean_of(&regions[0]) > VIDEO_MIN_MEAN, "{size:?}: the preview video draws nothing: mean {}", mean_of(&regions[0]));
		assert!(change > VIDEO_MIN_CHANGE, "{size:?}: the preview video stands still: change {change}");
	}
}
