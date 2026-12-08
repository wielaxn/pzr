//! The moodle panels of the client with the real install's pictures (spec/ui/body-and-moodles.md BM1 to BM8, widgets-java V6): where the four panels stand, what the
//! first one draws for the levels it is fed, and the search mode the death event switches off. Needs the install named in `.local/config.toml` and the API list; without
//! them the tests say so and pass.

use pz_lua_api::{ClientStart, DEFAULT_SURFACE_LIST, LuaHost, MoodleKind, MoodleLevels};
use pz_probe_kit::config::{oracle_install, repo_root};
use pz_ui::{DrawItem, Quad};

/// The time between two frames in milliseconds (60 frames a second).
const FRAME_MS: f64 = 1000.0 / 60.0;
/// The frames that bring a slot to its place: 500 pixels at 15 percent of the rest a frame is below 0.8 pixel after 40 frames.
const SETTLE_FRAMES: u32 = 60;
/// The three pictures of one slot.
const QUADS_PER_SLOT: usize = 3;
/// The slot step at icon size 32, and the panel's place (spec P6.1).
const SLOT_STEP: f32 = 42.0;
const PANEL_LEFT: f32 = 1238.0;
const PANEL_TOP: f32 = 120.0;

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

struct Frames {
	host: LuaHost,
	tick: u32,
}

impl Frames {
	fn new(host: LuaHost) -> Frames {
		Frames {
			host,
			tick: 0,
		}
	}

	fn run(
		&mut self,
		count: u32,
	) {
		for _ in 0..count {
			self.tick += 1;
			self.host.run_frame(f64::from(self.tick) * FRAME_MS).expect("a frame runs");
		}
	}

	/// The quads of the last finished frame at the right edge, where the menu has some of its own before the panel's.
	fn panel_quads(&self) -> Vec<Quad> {
		self.host
			.take_frame()
			.items
			.into_iter()
			.filter_map(|item| match item {
				DrawItem::Quad(quad) if quad.corners[0][0] >= PANEL_LEFT - 20.0 => Some(quad),
				_ => None,
			})
			.collect()
	}
}

fn number(
	host: &LuaHost,
	chunk: &str,
) -> f64 {
	host.lua().eval(chunk, "=moodle-test").expect("runs")[0].as_number().expect("a number")
}

fn levels(set: &[(MoodleKind, u8)]) -> MoodleLevels {
	let mut levels = MoodleLevels::default();
	for (kind, level) in set {
		levels.set(*kind, *level);
	}
	levels
}

// ledger: ui.body.moodle.layout.001
// spec P6.1 and W9 (one player, 1280 by 720): the first panel is at 1238, 120, 32 by 720 and shown; the second has its place too and is hidden; the third is at the middle of the
// width, 598, and the fourth at 1238, both at y 384, hidden.
#[test]
fn the_four_panels_stand_where_the_stock_measured() {
	let Some(host) = booted() else {
		return;
	};
	let mut frames = Frames::new(host);
	frames.run(2);
	let read = |slot: u32, call: &str| {
		number(&frames.host, &format!("return UIManager.getMoodleUI({slot}):{call}()"))
	};
	let places = [
		(1238.0, 120.0, true),
		(1238.0, 120.0, false),
		(598.0, 384.0, false),
		(1238.0, 384.0, false),
	];
	for (slot, (x, y, shown)) in places.into_iter().enumerate() {
		let slot = slot as u32;
		assert_eq!((read(slot, "getX"), read(slot, "getY")), (x, y), "panel {slot}");
		assert_eq!((read(slot, "getWidth"), read(slot, "getHeight")), (32.0, 720.0));
		let visible = frames
			.host
			.lua()
			.eval(&format!("return UIManager.getMoodleUI({slot}):isVisible()"), "=moodle-test");
		assert_eq!(visible.expect("runs")[0].as_bool(), Some(shown), "panel {slot} shown");
	}
}

// ledger: ui.body.moodle.draw.001
// spec BM2, BM3 and P6.4 (probe d6b): three pictures a slot, 42 pixels apart from y 120, the background at levels 2, 4 and 3 in (191, 64, 64), (255, 0, 0) and (223, 32, 32), in the stock's order.
#[test]
fn the_panel_draws_three_pictures_for_each_shown_moodle_in_the_stocks_order() {
	let Some(host) = booted() else {
		return;
	};
	host.lua()
		.exec("local panel = UIManager.getMoodleUI(0) UIManager.AddUI(panel)", "=moodle-test")
		.expect("the panel joins the roots");
	let mut frames = Frames::new(host);
	frames.run(SETTLE_FRAMES);
	let behind_the_panel = frames.panel_quads().len();
	let fed = levels(&[
		(MoodleKind::Pain, 3),
		(MoodleKind::Bleeding, 4),
		(MoodleKind::Injured, 2),
		(MoodleKind::FoodEaten, 2),
	]);
	frames.host.client().moodle_levels.set(Some(fed));
	frames.run(SETTLE_FRAMES);
	let quads: Vec<Quad> = frames.panel_quads().into_iter().skip(behind_the_panel).collect();
	assert_eq!(quads.len(), 3 * QUADS_PER_SLOT, "Food Eaten at level 2 has no slot");
	let colour_of_background = |slot: usize| quads[slot * QUADS_PER_SLOT].colour;
	let near = |found: [u8; 4], wanted: [u8; 4]| {
		found.iter().zip(wanted).all(|(found, wanted)| found.abs_diff(wanted) <= 1)
	};
	assert!(near(colour_of_background(0), [191, 64, 64, 255]), "Injured level 2");
	assert!(near(colour_of_background(1), [255, 0, 0, 255]), "Bleeding level 4");
	assert!(near(colour_of_background(2), [223, 32, 32, 255]), "Pain level 3");
	for slot in 0..3 {
		let top = quads[slot * QUADS_PER_SLOT].corners[0][1];
		assert_eq!(top, PANEL_TOP + slot as f32 * SLOT_STEP, "slot {slot} is in place");
	}
}

// ledger: ui.searchmode.switch.001
// spec call-census: the shipped search manager's `destroyUI` calls `getSearchMode():setEnabled(player, false)` when the player dies.
#[test]
fn the_search_mode_answers_the_switch_the_death_event_turns_off() {
	let Some(host) = booted() else {
		return;
	};
	host.lua()
		.exec(
			"getSearchMode():setEnabled(0, true) getSearchMode():setEnabled(0, false)",
			"=search-test",
		)
		.expect("the search mode answers");
}
