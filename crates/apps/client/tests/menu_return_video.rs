//! The videos of the main menu after every route back to it: the tutorial button (the tutorial is not built, the menu is made again), a reset of the Lua
//! world, and the exit from a game (`game_start.rs`). The title screen's video and the new game screen's preview must play in the menu that comes back
//! as in the first menu of the process. Skipped with a message when the install, the API list, the Bink runtime or a GPU is missing.

use pz_client::menu::lua_menu::{LuaMenu, MenuOptions};
use pz_core::local_config::{oracle_install, repo_root};
use pz_render_shared::gpu::{AdapterPreference, GpuContext};
use pz_render_shared::output::Picture;
use pz_render_ui::{UiFrame, UiPainter};
use pz_render_window::menu_window::MenuFrames;

const SIZE: (u32, u32) = (1280, 720);
const FRAME_MS: f64 = 1000.0 / 60.0;
const FRAMES_BEFORE_THE_ROUTE: u32 = 60;
const FRAMES_TO_COME_BACK: u32 = 40;
const FRAMES_TO_PLAY: u32 = 60;
const FRAMES_BETWEEN_PICTURES: u32 = 120;
/// The mean of the three colour channels, out of 255, below which a picture counts as black (the title video's mean is about 40).
const MIN_MEAN: f64 = 8.0;
/// The mean absolute difference per channel between two pictures 2 seconds apart, under which a video counts as standing still.
const MIN_CHANGE: f64 = 0.5;

const START_TUTORIAL: &str = "MainScreen.instance:startTutorial()";
const RESET_LUA: &str = r#"getCore():ResetLua("default", "test")"#;
const OPEN_NEW_GAME_SCREEN: &str = r#"
ActiveMods.getById("currentGame"):copyFrom(ActiveMods.getById("default"))
MainScreen.instance.soloScreen:setVisible(true)
"#;

struct Rig {
	menu: LuaMenu,
	painter: UiPainter,
	step: u32,
	last: UiFrame,
}

impl Rig {
	fn start() -> Option<Rig> {
		let Ok(install) = oracle_install() else {
			eprintln!("skipped: no install in .local/config.toml");
			return None;
		};
		if !repo_root().join(".local/lua-api/surface.txt").is_file() {
			eprintln!("skipped: no .local/lua-api/surface.txt");
			return None;
		}
		if !pz_video::library_path(&install).is_file() {
			eprintln!("skipped: the install has no Bink runtime");
			return None;
		}
		let Ok(context) = GpuContext::open(AdapterPreference::Automatic) else {
			eprintln!("skipped: no GPU adapter");
			return None;
		};
		let menu = LuaMenu::boot(&install, SIZE, &MenuOptions::default()).expect("the client Lua boots to the menu");
		Some(Rig { menu, painter: UiPainter::new(&context), step: 0, last: UiFrame::default() })
	}

	fn frames(&mut self, count: u32) {
		for _ in 0..count {
			self.step += 1;
			self.last = self.menu.frame(f64::from(self.step) * FRAME_MS, SIZE).expect("a menu frame runs");
		}
	}

	fn lua(&self, chunk: &str) {
		self.menu.host().lua().exec(chunk, "=menu-return").expect("the chunk runs");
	}

	/// The picture the window draws first: the engine's background, the title video.
	fn picture(&mut self) -> Picture {
		self.menu.host().settle_video();
		let behind = self.menu.background().expect("the menu has a background");
		let textures = self.menu.textures();
		self.painter.paint_to_picture(&behind, &textures, SIZE, [0.0, 0.0, 0.0, 1.0]).expect("the picture is read back")
	}

	/// Two pictures of the title video, 2 seconds apart.
	fn title_pictures(&mut self) -> [Picture; 2] {
		self.frames(FRAMES_TO_PLAY);
		let first = self.picture();
		self.frames(FRAMES_BETWEEN_PICTURES);
		let second = self.picture();
		[first, second]
	}
}

fn mean_channel(picture: &Picture) -> f64 {
	let total: u64 = picture.rgba.as_chunks::<4>().0.iter().map(|p| u64::from(p[0]) + u64::from(p[1]) + u64::from(p[2])).sum();
	total as f64 / (picture.rgba.len() / 4) as f64 / 3.0
}

fn mean_change(first: &Picture, second: &Picture) -> f64 {
	let total: u64 = first.rgba.iter().zip(&second.rgba).map(|(a, b)| u64::from(a.abs_diff(*b))).sum();
	total as f64 / first.rgba.len() as f64
}

fn assert_title_video_plays(rig: &mut Rig, route: &str) {
	let [first, second] = rig.title_pictures();
	assert!(mean_channel(&first) > MIN_MEAN, "{route}: the title video draws nothing: mean {}", mean_channel(&first));
	assert!(mean_change(&first, &second) > MIN_CHANGE, "{route}: the title video stands still: change {}", mean_change(&first, &second));
}

/// The middle of the part of the window the new game screen's preview covers: from a tenth to nine tenths of the width, from a tenth to a half of the height.
fn preview_pixels(picture: &Picture) -> Vec<u8> {
	let (width, height) = (SIZE.0 as usize, SIZE.1 as usize);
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

/// The new game screen's preview: the interface's own picture (what the window paints over the title video) in the preview part is not black and it changes.
fn assert_preview_video_plays(rig: &mut Rig, route: &str) {
	rig.lua(OPEN_NEW_GAME_SCREEN);
	let mut regions = Vec::new();
	for wait in [FRAMES_TO_PLAY, FRAMES_BETWEEN_PICTURES] {
		rig.frames(wait);
		rig.menu.host().settle_video();
		rig.frames(1);
		let textures = rig.menu.textures();
		let picture = rig.painter.paint_to_picture(&rig.last, &textures, SIZE, [0.0, 0.0, 0.0, 1.0]).expect("the picture is read back");
		regions.push(preview_pixels(&picture));
	}
	let change = regions[0].iter().zip(&regions[1]).map(|(a, b)| f64::from(a.abs_diff(*b))).sum::<f64>() / regions[0].len() as f64;
	assert!(mean_of(&regions[0]) > MIN_MEAN, "{route}: the preview draws nothing: mean {}", mean_of(&regions[0]));
	assert!(change > MIN_CHANGE, "{route}: the preview stands still: change {change}");
}

fn assert_videos_play_after(route: &str, chunk: &str) {
	let Some(mut rig) = Rig::start() else {
		return;
	};
	rig.frames(FRAMES_BEFORE_THE_ROUTE);
	assert_title_video_plays(&mut rig, "before the route");
	rig.lua(chunk);
	rig.frames(FRAMES_TO_COME_BACK);
	assert_title_video_plays(&mut rig, route);
	assert_preview_video_plays(&mut rig, route);
}

#[test]
fn the_videos_play_after_the_tutorial_button() {
	assert_videos_play_after("after the tutorial button", START_TUTORIAL);
}

#[test]
fn the_videos_play_after_a_reset_of_the_lua() {
	assert_videos_play_after("after a reset", RESET_LUA);
}
