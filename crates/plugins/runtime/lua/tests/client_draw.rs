//! The draw calls with the real install's textures and fonts, through the client role of the Lua host (interface step U2): the quads the
//! calls put into the frame's draw list and the widths the text manager measures (spec/ui/drawing.md D11 to D29, spec/ui/fonts-and-text.md F7).
//! Needs the install named in `.local/config.toml` and the API list; without them the tests say so and pass.

use pz_lua_api::{ClientStart, DEFAULT_SURFACE_LIST, LuaHost};
use pz_probe_kit::config::{oracle_install, repo_root};
use pz_ui::{DrawItem, Quad};

fn booted() -> Option<LuaHost> {
	let Ok(install) = oracle_install() else {
		eprintln!("skipped: no install in .local/config.toml");
		return None;
	};
	if !repo_root().join(DEFAULT_SURFACE_LIST).is_file() {
		eprintln!("skipped: no API list at {DEFAULT_SURFACE_LIST} (tools/gen_lua_api)");
		return None;
	}
	Some(LuaHost::boot_client(&install, None, &ClientStart::default()).expect("the client boots"))
}

/// Runs the calls of `body` on a fresh element in the interface frame and gives the quads they made. The menu's own quads come first in the
/// list and the test element is a root added last, so its quads are the ones after the quads a frame without it holds.
fn draw(
	host: &LuaHost,
	body: &str,
) -> Vec<Quad> {
	host.run_menu_frame(1000.0).expect("a frame runs");
	let menu_quads = host.take_frame().quad_count();
	host.lua()
		.exec(
			&format!(
				"local t = {{}} function t.render(self) local e = self.javaObject {body} end \
				 local element = UIElement.new(t) t.javaObject = element element:setWidth(100) element:setHeight(100) \
				 UIManager.AddUI(element) PZR_DRAW_TEST = element"
			),
			"=draw-test",
		)
		.expect("the element is made");
	host.run_menu_frame(1016.0).expect("a frame runs");
	let frame = host.take_frame();
	host.lua()
		.exec("UIManager.RemoveElement(PZR_DRAW_TEST)", "=draw-test-remove")
		.expect("removes");
	frame
		.items
		.into_iter()
		.filter_map(|item| match item {
			DrawItem::Quad(quad) => Some(quad),
			DrawItem::Clip(_) => None,
		})
		.skip(menu_quads)
		.collect()
}

fn bounds(quad: &Quad) -> (f32, f32, f32, f32) {
	(quad.corners[0][0], quad.corners[0][1], quad.corners[2][0], quad.corners[2][1])
}

/// spec/ui/fonts-and-text.md F7 as measured: "Hello" in the Small font is 27 pixels wide, a nil font measures as Small, nil text is 0.
#[test]
fn the_text_manager_measures_with_the_font_files() {
	let Some(host) = booted() else {
		return;
	};
	let number =
		|chunk: &str| host.lua().eval(chunk, "=m").expect("runs")[0].as_number().expect("a number");
	assert_eq!(number("return getTextManager():MeasureStringX(UIFont.Small, 'Hello')"), 27.0);
	assert_eq!(number("return getTextManager():MeasureStringX(nil, 'Hello')"), 27.0);
	assert_eq!(number("return getTextManager():MeasureStringX(UIFont.Small, nil)"), 0.0);
	// F8: a text with a line feed is two lines of the Small font (line height 16 at size level 1).
	assert_eq!(number("return getTextManager():MeasureStringY(UIFont.Small, 'a\\nb')"), 32.0);
}

/// D25 and F11: left text is one quad for each glyph; a centred text starts half its measured width (27 for "Hello", cut to 13) to the left (D27).
#[test]
fn text_is_one_quad_per_glyph_and_centred_text_starts_left_of_x() {
	let Some(host) = booted() else {
		return;
	};
	// The menu has nothing at the right of its logo, so the quads there are the test's.
	let in_the_empty_area = |quads: Vec<Quad>| -> Vec<Quad> {
		quads.into_iter().filter(|q| q.corners[0][0] > 600.0 && q.corners[0][1] < 200.0).collect()
	};
	let left =
		in_the_empty_area(draw(&host, "e:DrawText(UIFont.Small, 'Hello', 700, 100, 1, 1, 1, 1)"));
	let centred = in_the_empty_area(draw(
		&host,
		"e:DrawTextCentre(UIFont.Small, 'Hello', 700, 100, 1, 1, 1, 1)",
	));
	assert_eq!(left.len(), 5, "the five glyphs of Hello");
	assert_eq!(centred.len(), 5);
	let half_of_the_measured_width = 13.0;
	assert_eq!(left[0].corners[0][0] - centred[0].corners[0][0], half_of_the_measured_width);
}

/// D15 and D24 with the real texture: the aspect fit of `Item_Axe` (31 by 31 of a 32 by 32 frame, offset 1) in a 64 by 64 box at (20, 20) is 62 by
/// 62 at (21, 21); the rotated draw with four arguments is drawn at the centre plus the element's place with half sizes of 15.
#[test]
fn texture_draws_use_the_trim_of_the_real_texture() {
	let Some(host) = booted() else {
		return;
	};
	let quads = draw(
		&host,
		"local t = getTexture('Item_Axe') e:DrawTextureScaledAspect(t, 20, 20, 64, 64, 1, 1, 1, 1) e:DrawTextureAngle(t, 250, 50, 0)",
	);
	assert!(
		quads.iter().any(|q| bounds(q) == (21.0, 21.0, 83.0, 83.0)),
		"the aspect fit is missing"
	);
	assert!(
		quads.iter().any(|q| bounds(q) == (235.0, 35.0, 265.0, 65.0)),
		"the rotated draw is missing"
	);
}
