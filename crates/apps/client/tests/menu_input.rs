//! The main menu with a mouse and a keyboard, rendered without a window (interface step U4): the pointer over a button highlights it, a click on OPTIONS
//! opens the options screen and hides the menu, Escape closes it, a text box takes focus and typed characters. The input is what a window gives, put into the
//! host's devices. Skipped with a message when the install, the API list or a GPU is missing.

use pz_client::menu::lua_menu::{LuaMenu, MenuOptions};
use pz_core::local_config::{oracle_install, repo_root};
use pz_render_shared::gpu::{AdapterPreference, GpuContext};
use pz_render_ui::{UiFrame, UiPainter};
use pz_render_window::menu_window::MenuFrames;

const SIZE: (u32, u32) = (1280, 720);
const FRAME_MS: f64 = 1000.0 / 60.0;
/// The frames the menu runs before the test starts, so the animations have settled.
const SETTLE_FRAMES: u32 = 90;
/// The OPTIONS button's words, in window pixels at 1280 by 720.
const OPTIONS_AT: (f32, f32) = (160.0, 523.0);
/// A pixel inside the grey the hovered button is filled with, and one in the tab bar of the options screen.
const BUTTON_PIXEL: (usize, usize) = (300, 523);
const OPTIONS_TITLE_PIXEL_BOX: (usize, usize, usize, usize) = (570, 85, 710, 105);

struct Session {
	menu: LuaMenu,
	painter: UiPainter,
	step: u32,
	frame: UiFrame,
}

impl Session {
	fn start() -> Option<Session> {
		let Ok(install) = oracle_install() else {
			eprintln!("skipped: no install in .local/config.toml");
			return None;
		};
		if !repo_root().join(".local/lua-api/surface.txt").is_file() {
			eprintln!("skipped: no .local/lua-api/surface.txt");
			return None;
		}
		let Ok(context) = GpuContext::open(AdapterPreference::Automatic) else {
			eprintln!("skipped: no GPU adapter");
			return None;
		};
		let menu = LuaMenu::boot(&install, SIZE, &MenuOptions::default()).expect("the menu boots");
		let mut session = Session {
			menu,
			painter: UiPainter::new(&context),
			step: 0,
			frame: UiFrame::default(),
		};
		session.run(SETTLE_FRAMES);
		Some(session)
	}

	fn run(
		&mut self,
		frames: u32,
	) {
		for _ in 0..frames {
			self.step += 1;
			self.frame =
				self.menu.frame(f64::from(self.step) * FRAME_MS, SIZE).expect("a frame runs");
		}
	}

	fn picture(&mut self) -> Vec<[u8; 4]> {
		let textures = self.menu.textures();
		let picture = self
			.painter
			.paint_to_picture(&self.frame, &textures, SIZE, [0.0, 0.0, 0.0, 1.0])
			.expect("the picture is read back");
		picture.rgba.as_chunks::<4>().0.to_vec()
	}

	fn input(
		&mut self,
		change: impl Fn(&mut pz_render_ui::HostInput),
	) {
		self.menu.with_input(&mut |input| change(input));
	}
}

fn at(
	picture: &[[u8; 4]],
	(x, y): (usize, usize),
) -> [u8; 4] {
	picture[y * SIZE.0 as usize + x]
}

fn bright_pixels(
	picture: &[[u8; 4]],
	(x0, y0, x1, y1): (usize, usize, usize, usize),
) -> usize {
	(y0..y1).flat_map(|y| (x0..x1).map(move |x| at(picture, (x, y)))).filter(|p| p[0] > 200).count()
}

#[test]
fn the_pointer_over_a_button_highlights_it_a_click_opens_the_options_and_escape_closes_them() {
	let Some(mut menu) = Session::start() else {
		return;
	};
	let before = at(&menu.picture(), BUTTON_PIXEL);
	menu.input(|input| input.move_pointer(OPTIONS_AT.0, OPTIONS_AT.1));
	menu.run(20);
	let hovered = at(&menu.picture(), BUTTON_PIXEL);
	assert!(
		hovered[0] > before[0] + 20,
		"the hovered button is not lighter: {before:?} then {hovered:?}"
	);
	menu.input(|input| input.press_button(0));
	menu.run(4);
	menu.input(|input| input.release_button(0));
	menu.run(40);
	let options = menu.picture();
	assert!(
		bright_pixels(&options, OPTIONS_TITLE_PIXEL_BOX) > 100,
		"the options screen's title is not drawn"
	);
	assert!(
		at(&options, (160, 665)) != [255, 255, 255, 255],
		"the main menu's buttons are still drawn"
	);
	assert!(menu.menu.callback_errors().is_empty(), "{:?}", menu.menu.callback_errors());
	menu.input(|input| input.press_key(1));
	menu.run(4);
	menu.input(|input| input.release_key(1));
	menu.run(40);
	let closed = menu.picture();
	assert_eq!(
		bright_pixels(&closed, OPTIONS_TITLE_PIXEL_BOX),
		0,
		"the options screen is still open after Escape"
	);
}

#[test]
fn a_text_box_takes_focus_from_a_click_and_the_typed_characters() {
	let Some(mut menu) = Session::start() else {
		return;
	};
	menu.menu.run_lua(
		"BOX = ISTextEntryBox:new('', 500, 300, 300, 26) BOX:initialise() BOX:instantiate() BOX:addToUIManager()",
	);
	menu.run(3);
	menu.input(|input| input.move_pointer(520.0, 312.0));
	menu.run(2);
	menu.input(|input| input.press_button(0));
	menu.run(3);
	menu.input(|input| input.release_button(0));
	menu.run(3);
	menu.input(|input| "Hi".chars().for_each(|c| input.type_character(c)));
	menu.run(3);
	assert_eq!(
		menu.menu
			.lua_text("return BOX.javaObject:getText() .. tostring(BOX.javaObject:isFocused())"),
		"Hitrue"
	);
}
