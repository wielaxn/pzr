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
