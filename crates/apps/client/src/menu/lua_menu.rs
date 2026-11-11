//! The menu frames from the host of the shipped Lua: one frame of the client's interface per call, and the draw list it made.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use pz_lua_api::{ClientStart, LuaHost};
use pz_options::ClientOptionsStore;
use pz_render_ui::{HostInput, InterfaceTextures, PointerMode, UiFrame};
use pz_render_window::menu_window::MenuFrames;

/// What the menu starts with: the stock's options (the file, then the command line's `option.` pairs) and the cache folder the Lua's files are in.
#[derive(Clone, Debug)]
pub struct MenuOptions {
	/// The client options: the language, the fonts, the controls the options screen shows, and the file it writes.
	pub store: ClientOptionsStore,
	/// The folder the client keeps its files in (the key bindings `Lua/keysB42.ini`, the list of video modes); none: those files do not exist.
	pub cache_dir: Option<PathBuf>,
}

impl Default for MenuOptions {
	fn default() -> Self {
		MenuOptions::from_store(&ClientStart::default().options, None)
	}
}

impl MenuOptions {
	/// The options the store holds now (`option.language=...` of the command line included).
	pub fn from_store(
		store: &ClientOptionsStore,
		cache_dir: Option<PathBuf>,
	) -> MenuOptions {
		MenuOptions {
			store: store.clone(),
			cache_dir,
		}
	}

	/// The option `language`.
	pub fn language(&self) -> &str {
		self.store.value("language").unwrap_or_default()
	}

	/// The option `fontSize`.
	pub fn font_size(&self) -> u32 {
		self.store.value("fontSize").and_then(|text| text.parse().ok()).unwrap_or(0)
	}

	/// The option `enableDyslexicFont`.
	pub fn dyslexic_font(&self) -> bool {
		self.store.value("enableDyslexicFont") == Some("true")
	}

	/// The option `lockCursorToWindow`: the pointer is kept in the window and drawn by the engine.
	pub fn lock_cursor(&self) -> bool {
		self.store.value("lockCursorToWindow") == Some("true")
	}
}

/// The shipped interface Lua booted to the main menu, run frame by frame.
pub struct LuaMenu {
	host: LuaHost,
	textures: Arc<InterfaceTextures>,
	/// The first lines of the callback errors already told on the terminal: a button the Lua wires to a call the engine does not have yet fails the
	/// same way at every click, and it is told once.
	told_errors: HashSet<String>,
}

impl LuaMenu {
	/// Boots the client role of the Lua host on `install` for a window of `window` pixels and enters the main menu.
	pub fn boot(
		install: &Path,
		window: (u32, u32),
		options: &MenuOptions,
	) -> Result<LuaMenu, String> {
		let mut start = ClientStart::default().with_options(options.store.clone());
		start.resolution.new_width = window.0;
		start.resolution.new_height = window.1;
		start.cache_dir.clone_from(&options.cache_dir);
		let host = LuaHost::boot_client(install, None, &start)?;
		host.client().input.lock_cursor.set(options.lock_cursor());
		let textures = host.textures();
		Ok(LuaMenu {
			host,
			textures,
			told_errors: HashSet::new(),
		})
	}

	/// Tells on the terminal each kind of callback error the first time it is raised.
	fn tell_new_errors(&mut self) {
		for error in self.host.callback_errors() {
			let first_line = error.lines().next().unwrap_or_default().to_owned();
			if self.told_errors.insert(first_line.clone()) {
				eprintln!("menu: the Lua raised an error in {first_line}");
			}
		}
	}

	/// Runs Lua in the client's VM (a test or a probe sets a scene up with it).
	pub fn run_lua(
		&self,
		chunk: &str,
	) {
		self.host.lua().exec(chunk, "=menu-lua").expect("the chunk runs");
	}

	/// The text of the first result of a chunk.
	pub fn lua_text(
		&self,
		chunk: &str,
	) -> String {
		let values = self.host.lua().eval(chunk, "=menu-lua").expect("the chunk runs");
		values.first().and_then(|v| v.as_text()).unwrap_or_default()
	}

	/// What the Lua's callbacks raised, for the end of a run.
	pub fn callback_errors(&self) -> Vec<String> {
		self.host.callback_errors()
	}
}

impl MenuFrames for LuaMenu {
	fn frame(
		&mut self,
		now_ms: f64,
		window: (u32, u32),
	) -> Result<UiFrame, String> {
		self.host.set_display_size(window.0, window.1);
		self.host.run_menu_frame(now_ms)?;
		self.tell_new_errors();
		Ok(self.host.take_frame())
	}

	fn textures(&self) -> Arc<InterfaceTextures> {
		self.textures.clone()
	}

	fn with_input(
		&mut self,
		change: &mut dyn FnMut(&mut HostInput),
	) {
		self.host.with_input(|input| change(input));
	}

	fn pointer_mode(&self) -> PointerMode {
		self.host.pointer_mode()
	}
}
