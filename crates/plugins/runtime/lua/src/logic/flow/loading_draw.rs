//! The loading screen's picture (spec/ui/boot-and-flow.md B15): the loading text with its dots and the intro texts of a new game, or a quick tip, and the
//! prompt that asks for the click once the world is built. Nothing from the interface's tree is drawn: the interface manager is suspended.

use pz_assets::DEFAULT_FONT;
use pz_lua_classes::support::client::ClientState;
use pz_ui::logic::draw::text_quads::{TextAnchor, TextCall, draw_text};
use pz_ui::{ElementPlace, Tint};

use super::loading_screen::LoadingScreen;

/// The translation keys of the screen's texts.
const LOADING_KEY: &str = "UI_Loading";
const INTRO_KEYS: [&str; 3] = ["UI_Intro1", "UI_Intro2", "UI_Intro3"];
const CLICK_KEY: &str = "UI_ClickToSkip";
/// The prefix of the quick tips' keys, and of the joke tips among them (B15 d).
const TIP_PREFIX: &str = "UI_quick_tip";
const JOKE_TIP_PREFIX: &str = "UI_quick_tip_joke";
/// The font of the intro texts and of the tip (measured: the stock's intro text is set in the `Intro` font), and of the loading text and the prompt.
const INTRO_FONT: &str = "Intro";
const SMALL_TEXT_FONT: &str = "Small";
/// The intro text and the tip are centred on the middle of the screen; the loading text and the prompt are centred this many pixels above the bottom
/// (measured on the stock's pictures at 1280 by 720: the intro text's lines span rows 348 to 371, the loading text's rows 662 to 673).
// pzr:dev D244 the loading screen's text positions are taken from the stock's pictures at 1280 by 720 and kept as an offset from the middle and from the bottom; other sizes are not measured
const MIDDLE_FRACTION: f64 = 0.5;
const BOTTOM_OFFSET: f64 = 52.5;
/// The loading text's alpha (measured: its brightest pixel is 127 of 255 on black).
const LOADING_TEXT_ALPHA: f64 = 0.5;
/// The dots after the loading text.
const DOT: &str = ".";

/// Draws one text in `font_name` centred at the horizontal middle of the screen and at `centre_y` rows down.
fn centred_text(
	client: &ClientState,
	font_name: &str,
	text: &str,
	centre_y: f64,
	alpha: f64,
) {
	let font =
		client.fonts.borrow().font(font_name).or_else(|| client.fonts.borrow().font(DEFAULT_FONT));
	let Some(font) = font else {
		return;
	};
	let (width, _) = client.screen.get();
	let call = TextCall {
		x: f64::from(width) / 2.0,
		y: centre_y - f64::from(font.font.line_height()) / 2.0,
		tint: Tint::white(alpha),
		anchor: TextAnchor::Centre,
		skips_off_screen: false,
	};
	let mut frame = client.frame.borrow_mut();
	for quad in draw_text(&ElementPlace::WINDOW, &font, text, call) {
		frame.push_quad(quad);
	}
}

fn translated(
	client: &ClientState,
	key: &str,
) -> String {
	client.texts.borrow().get_text(key, &[]).unwrap_or_else(|| key.to_owned())
}

/// The quick tips' keys in key order, the joke ones apart.
fn tip_keys(client: &ClientState) -> (Vec<String>, Vec<String>) {
	let mut plain = Vec::new();
	let mut jokes = Vec::new();
	for (key, _) in client.texts.borrow().interface_pairs() {
		if key.starts_with(JOKE_TIP_PREFIX) {
			jokes.push(key);
		} else if key.starts_with(TIP_PREFIX) {
			plain.push(key);
		}
	}
	(plain, jokes)
}

/// The key of the tip a screen shows: a joke tip one time in `JOKE_ONE_IN`, else a plain one; `seed` makes the choice (the tip is random and not compared).
const JOKE_ONE_IN: u64 = 13;
pub fn tip_key(
	client: &ClientState,
	seed: u64,
) -> Option<String> {
	let (plain, jokes) = tip_keys(client);
	let pool = if seed.is_multiple_of(JOKE_ONE_IN) && !jokes.is_empty() {
		&jokes
	} else {
		&plain
	};
	pool.get((seed / JOKE_ONE_IN) as usize % pool.len().max(1)).cloned()
}

/// Draws the loading screen: the new game's loading text while the world is built and its intro texts, or the tip; the prompt once the world is ready.
pub fn draw_loading(
	client: &ClientState,
	screen: &LoadingScreen,
	tip: Option<&str>,
) {
	client.frame.borrow_mut().items.clear();
	let (_, height) = client.screen.get();
	let middle = f64::from(height) * MIDDLE_FRACTION;
	let bottom = f64::from(height) - BOTTOM_OFFSET;
	if !screen.is_world_ready() {
		let dots = DOT.repeat(screen.dots());
		let loading = translated(client, LOADING_KEY).replace('.', "");
		centred_text(
			client,
			SMALL_TEXT_FONT,
			&format!("{loading}{dots}"),
			bottom,
			LOADING_TEXT_ALPHA,
		);
	}
	if screen.new_game {
		if let Some((index, alpha)) = screen.intro() {
			centred_text(client, INTRO_FONT, &translated(client, INTRO_KEYS[index]), middle, alpha);
		}
	} else if let Some(key) = tip {
		centred_text(client, INTRO_FONT, &translated(client, key), middle, 1.0);
	}
	if screen.prompt_due() {
		centred_text(
			client,
			SMALL_TEXT_FONT,
			&translated(client, CLICK_KEY),
			bottom,
			screen.prompt_alpha(),
		);
	}
	let finished = client.frame.borrow_mut().take();
	*client.finished_frame.borrow_mut() = finished;
}
