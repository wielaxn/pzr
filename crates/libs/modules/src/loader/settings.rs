//! `settings/modules.toml`: which modules are enabled and in which order, the state of the vanilla shim, the game, and the workshop mods the
//! player enabled (spec/mods/pzr-layout.md PM3.1, PM5.4, PM5.6).
//!
//! ```toml
//! enabled = ["my_module", "another"]   # the player's modules, in the player's order
//! disabled = ["debug"]                 # built-in modules the player turned off
//! game = "vanilla"                     # which game the session plays
//! [vanilla]
//! state = "game"                       # "game", "data" or "off"
//! [vanilla.mods]
//! enabled = ["SomeWorkshopId"]         # workshop mods in the player's order
//! ```
//!
//! (TOML cannot hold `vanilla = "game"` and a `[vanilla.mods]` table together, so the state is `vanilla.state`.)

use std::path::Path;

/// What the shim mounts (spec PM5.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum VanillaState {
	/// The install's data and the shipped Lua, with the workshop mods.
	#[default]
	Game,
	/// The install as content only.
	Data,
	/// Nothing of the install is read.
	Off,
}

impl VanillaState {
	pub fn word(self) -> &'static str {
		match self {
			VanillaState::Game => "game",
			VanillaState::Data => "data",
			VanillaState::Off => "off",
		}
	}

	fn parse(text: &str) -> Option<VanillaState> {
		[VanillaState::Game, VanillaState::Data, VanillaState::Off]
			.into_iter()
			.find(|state| state.word() == text)
	}
}

/// The player's choices.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ModuleSettings {
	pub enabled: Vec<String>,
	pub disabled: Vec<String>,
	pub game: Option<String>,
	pub vanilla_state: VanillaState,
	pub workshop_mods: Vec<String>,
}

impl ModuleSettings {
	/// Reads the file; a missing file is the default settings, a file that cannot be read or parsed is an error with its reason.
	pub fn read(path: &Path) -> Result<ModuleSettings, String> {
		let text = match std::fs::read_to_string(path) {
			Ok(text) => text,
			Err(why) if why.kind() == std::io::ErrorKind::NotFound => {
				return Ok(ModuleSettings::default());
			}
			Err(why) => return Err(format!("{}: {why}", path.display())),
		};
		ModuleSettings::parse(&text).map_err(|why| format!("{}: {why}", path.display()))
	}

	pub fn parse(text: &str) -> Result<ModuleSettings, String> {
		let table: toml::Table = text
			.parse()
			.map_err(|why: toml::de::Error| why.to_string())?;
		let vanilla = table.get("vanilla").and_then(toml::Value::as_table);
		let state_word = vanilla
			.and_then(|v| v.get("state"))
			.and_then(toml::Value::as_str);
		let vanilla_state = match state_word {
			None => VanillaState::Game,
			Some(word) => VanillaState::parse(word).ok_or_else(|| {
				format!("`vanilla.state` must be game, data or off, not `{word}`")
			})?,
		};
		let mods = vanilla
			.and_then(|v| v.get("mods"))
			.and_then(toml::Value::as_table);
		Ok(ModuleSettings {
			enabled: text_list(&table, "enabled")?,
			disabled: text_list(&table, "disabled")?,
			game: table
				.get("game")
				.and_then(toml::Value::as_str)
				.map(str::to_owned),
			vanilla_state,
			workshop_mods: match mods {
				Some(mods) => text_list(mods, "enabled")?,
				None => Vec::new(),
			},
		})
	}

	/// The file's text.
	pub fn to_text(&self) -> String {
		let mut text = String::new();
		text.push_str(&format!("enabled = {}\n", quoted_list(&self.enabled)));
		text.push_str(&format!("disabled = {}\n", quoted_list(&self.disabled)));
		if let Some(game) = &self.game {
			text.push_str(&format!("game = {}\n", quoted(game)));
		}
		text.push_str(&format!(
			"\n[vanilla]\nstate = \"{}\"\n",
			self.vanilla_state.word()
		));
		text.push_str(&format!(
			"\n[vanilla.mods]\nenabled = {}\n",
			quoted_list(&self.workshop_mods)
		));
		text
	}

	/// Writes the file, making its folder. This is the settings folder, never `modules/` (spec PM1.7).
	pub fn write(&self, path: &Path) -> Result<(), String> {
		if let Some(parent) = path.parent() {
			std::fs::create_dir_all(parent)
				.map_err(|why| format!("{}: {why}", parent.display()))?;
		}
		std::fs::write(path, self.to_text()).map_err(|why| format!("{}: {why}", path.display()))
	}

	/// Puts a module in the enabled list (at the end) and out of the disabled list.
	pub fn enable(&mut self, namespace: &str) {
		self.disabled.retain(|n| n != namespace);
		if !self.enabled.iter().any(|n| n == namespace) {
			self.enabled.push(namespace.to_owned());
		}
	}

	/// Takes a module out of the enabled list and puts it in the disabled list (which is what turns a built-in module off).
	pub fn disable(&mut self, namespace: &str) {
		self.enabled.retain(|n| n != namespace);
		if !self.disabled.iter().any(|n| n == namespace) {
			self.disabled.push(namespace.to_owned());
		}
	}
}

fn text_list(table: &toml::Table, key: &str) -> Result<Vec<String>, String> {
	let Some(value) = table.get(key) else {
		return Ok(Vec::new());
	};
	value
		.as_array()
		.into_iter()
		.flatten()
		.map(|item| item.as_str().map(str::to_owned))
		.collect::<Option<Vec<_>>>()
		.ok_or_else(|| format!("`{key}` must be a list of text"))
}

/// A TOML basic string.
fn quoted(text: &str) -> String {
	let mut out = String::from("\"");
	for c in text.chars() {
		match c {
			'"' => out.push_str("\\\""),
			'\\' => out.push_str("\\\\"),
			'\n' => out.push_str("\\n"),
			'\t' => out.push_str("\\t"),
			c if c.is_control() => out.push_str(&format!("\\u{:04x}", u32::from(c))),
			c => out.push(c),
		}
	}
	out.push('"');
	out
}

fn quoted_list(items: &[String]) -> String {
	let quoted: Vec<String> = items.iter().map(|item| quoted(item)).collect();
	format!("[{}]", quoted.join(", "))
}
