//! The headless client of the tests: a Lua VM over an empty world with the client's classes, the library loaded from its module folder, and frames that
//! run the interface update (with the pointer routing) and the render order. No window, no GPU and no install: the built-in font draws the text.

use std::cell::{Cell, RefCell};
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::atomic::{AtomicUsize, Ordering};

use pz_actors::headless::{CharacterHost, HostSetup};
use pz_lua::{Lua, LuaOptions, Value};
use pz_lua_api::{EventRegistry, HostApi, run_menu_frame};
use pz_lua_classes::sim_api::{CellLayout, OptionBook, SimApi, SimInputs, install_sim_api};
use pz_lua_classes::support::client::SharedClient;
use pz_ui::{ClipEdit, DrawItem, Quad};
use pz_ui_kit::{bundled_module_folder, install};

const FRAME_MS: f64 = 1000.0 / 60.0;

pub struct Kit {
	pub lua: Lua,
	api: SimApi,
	events: EventRegistry,
	frame: Cell<u32>,
	cache: RefCell<Option<PathBuf>>,
}

/// A client with the library loaded from the repository's module folder.
pub fn kit() -> Kit {
	let world = Rc::new(RefCell::new(CharacterHost::new(1, HostSetup::default())));
	let inputs = SimInputs {
		options: OptionBook::default(),
		professions: Vec::new(),
		cell: CellLayout {
			room_from: (0, 0),
			room_to: (0, 0),
		},
	};
	let lua = Lua::new(LuaOptions::default()).expect("the VM starts");
	let api = install_sim_api(&lua, world, inputs).expect("the API installs");
	let host = HostApi::for_client(api.host().client().clone()).over_world_locations(api.host());
	host.install_globals(&lua).expect("the globals install");
	let events = host.event_registry().expect("the event registry");
	api.host().client().install_builtin_fonts();
	install(&lua, &bundled_module_folder())
		.unwrap_or_else(|why| panic!("the library loads: {why}"));
	Kit {
		lua,
		api,
		events,
		frame: Cell::new(0),
		cache: RefCell::new(None),
	}
}

/// A scratch folder of this process, empty, for a cache folder.
pub fn scratch(name: &str) -> PathBuf {
	static CALLS: AtomicUsize = AtomicUsize::new(0);
	let call = CALLS.fetch_add(1, Ordering::Relaxed);
	let folder =
		std::env::temp_dir().join(format!("pz-ui-kit-{name}-{}-{call}", std::process::id()));
	let _ = std::fs::remove_dir_all(&folder);
	std::fs::create_dir_all(&folder).unwrap();
	folder
}

impl Kit {
	pub fn client(&self) -> &SharedClient {
		self.api.host().client()
	}

	/// Runs a chunk and gives its results.
	pub fn run(
		&self,
		source: &str,
	) -> Vec<Value> {
		self.lua.eval(source, "=test").unwrap_or_else(|e| panic!("{e}"))
	}

	pub fn text(
		&self,
		source: &str,
	) -> String {
		self.run(source)
			.first()
			.and_then(Value::as_text)
			.unwrap_or_else(|| panic!("no text from {source}"))
	}

	pub fn number(
		&self,
		source: &str,
	) -> f64 {
		self.run(source)
			.first()
			.and_then(Value::as_number)
			.unwrap_or_else(|| panic!("no number from {source}"))
	}

	pub fn flag(
		&self,
		source: &str,
	) -> bool {
		matches!(self.run(source).first(), Some(Value::Bool(true)))
	}

	/// Gives the client a cache folder, so the layout file has a place.
	pub fn use_cache(
		&self,
		folder: PathBuf,
	) {
		self.client().cache_dir.replace(Some(folder.clone()));
		self.cache.replace(Some(folder));
	}

	/// One frame: the pointer and keys of the host, the update, the render order.
	pub fn frame(&self) {
		let frame = self.frame.get() + 1;
		self.frame.set(frame);
		run_menu_frame(&self.lua, self.client(), &self.events, f64::from(frame) * FRAME_MS)
			.expect("a frame runs");
	}

	pub fn frames(
		&self,
		count: u32,
	) {
		for _ in 0..count {
			self.frame();
		}
	}

	/// The time of the frame last run, in milliseconds.
	pub fn now_ms(&self) -> f64 {
		f64::from(self.frame.get()) * FRAME_MS
	}

	/// Advances the clock by `ms` with frames.
	pub fn wait_ms(
		&self,
		ms: f64,
	) {
		let frames = (ms / FRAME_MS).ceil() as u32;
		self.frames(frames.max(1));
	}

	pub fn move_pointer(
		&self,
		x: f32,
		y: f32,
	) {
		self.client().input.host.borrow_mut().move_pointer(x, y);
	}

	pub fn press(&self) {
		self.client().input.host.borrow_mut().press_button(0);
	}

	pub fn release(&self) {
		self.client().input.host.borrow_mut().release_button(0);
	}

	pub fn turn_wheel(
		&self,
		notches: i32,
	) {
		self.client().input.host.borrow_mut().turn_wheel(notches);
	}

	/// Moves the pointer, presses, and runs two frames (the press is seen on the first).
	pub fn click_at(
		&self,
		x: f32,
		y: f32,
	) {
		self.move_pointer(x, y);
		self.frames(2);
		self.press();
		self.frames(2);
		self.release();
		self.frames(2);
	}

	/// The draw list of the last frame.
	pub fn items(&self) -> Vec<DrawItem> {
		self.client().finished_frame.borrow().items.clone()
	}

	/// The flat rectangles of the last frame as (x, y, width, height, colour).
	pub fn rectangles(&self) -> Vec<(f32, f32, f32, f32, [u8; 4])> {
		self.items()
			.into_iter()
			.filter_map(|item| match item {
				DrawItem::Quad(quad) if quad.picture.is_none() => Some(rectangle_of(&quad)),
				_ => None,
			})
			.collect()
	}

	/// The glyph quads of the last frame (the quads that sample a picture), in drawing order.
	pub fn glyphs(&self) -> Vec<Quad> {
		self.items()
			.into_iter()
			.filter_map(|item| match item {
				DrawItem::Quad(quad) if quad.picture.is_some() => Some(quad),
				_ => None,
			})
			.collect()
	}

	/// The clip changes of the last frame, in order.
	pub fn clips(&self) -> Vec<ClipEdit> {
		self.items()
			.into_iter()
			.filter_map(|item| match item {
				DrawItem::Clip(edit) => Some(edit),
				_ => None,
			})
			.collect()
	}
}

fn rectangle_of(quad: &Quad) -> (f32, f32, f32, f32, [u8; 4]) {
	let (left, top) = (quad.corners[0][0], quad.corners[0][1]);
	let (right, bottom) = (quad.corners[2][0], quad.corners[2][1]);
	(left, top, right - left, bottom - top, quad.colour)
}
