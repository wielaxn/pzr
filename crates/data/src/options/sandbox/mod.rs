//! The sandbox options of a game: the 269 stock options plus the ones mods declare, their values, and the files
//! and presets that fill them. spec: data.options.sandbox.001.
//!
//! - [`SandboxOptions`] holds the table and values; setting from text follows V1 and V2, from Lua values V3.
//! - [`files`] reads and writes the server `SandboxVars` file, presets and the old zombie file (F2 to F10).
//! - [`save_file`] reads and writes the world's `map_sand.bin` (F7).
//! - [`derived`] holds the values computed from options (D1 to D7).

pub mod derived;
pub mod files;
pub mod save_file;
mod upgrade;

use super::java_text::double_text;
use super::lua_data::LuaValue;
use super::mod_options::ModOptionFile;
use super::option::{OptionDef, OptionKind, OptionSet, OptionValue, SetError};
use super::tables::sandbox_option_defs;

/// The sandbox options format version the game writes (F5).
pub const SANDBOX_FORMAT_VERSION: i64 = 6;

/// The sandbox options of one game.
#[derive(Debug, Clone)]
pub struct SandboxOptions {
    options: OptionSet,
}

impl Default for SandboxOptions {
    fn default() -> Self {
        SandboxOptions::new()
    }
}

impl SandboxOptions {
    /// T4, V5: the stock options at their defaults.
    pub fn new() -> SandboxOptions {
        SandboxOptions {
            options: OptionSet::new(sandbox_option_defs()),
        }
    }

    /// M4: appends the options a mod declared.
    pub fn add_mod_options(&mut self, file: ModOptionFile) {
        for def in file.options {
            self.options.push(def);
        }
    }

    /// The options with their definitions and values, in table order.
    pub fn options(&self) -> &OptionSet {
        &self.options
    }

    /// The text form of an option's current value.
    pub fn value_text(&self, name: &str) -> Option<String> {
        self.options.value_text(name)
    }

    /// V1, V2: sets an option from text; a rejected text changes nothing.
    pub fn set_text(&mut self, name: &str, text: &str) -> Result<(), SetError> {
        self.options.set_text(name, text)
    }

    /// V3: sets an option from a Lua value (`SandboxOptions:set`). Nothing changes for an unknown name, a value
    /// the option ignores, or a text that is rejected.
    pub fn set_lua_value(&mut self, name: &str, value: &LuaValue) {
        let Some(def) = self.options.def(name) else {
            return;
        };
        let Some(text) = lua_value_text(def, value) else {
            return;
        };
        let _ = self.options.set_text(name, &text);
    }

    /// V5: back to the defaults.
    pub fn reset_to_defaults(&mut self) {
        self.options.reset_to_defaults();
    }

    /// V5: the current values become the defaults.
    pub fn set_defaults_to_current(&mut self) {
        self.options.set_defaults_to_current();
    }

    /// The name of every option in table order, with its value text.
    pub fn value_texts(&self) -> Vec<(String, String)> {
        self.options
            .defs()
            .iter()
            .zip(self.options.values())
            .map(|(def, value)| (def.name.clone(), value.text()))
            .collect()
    }

    pub(crate) fn defs(&self) -> &[OptionDef] {
        self.options.defs()
    }

    pub(crate) fn values(&self) -> &[OptionValue] {
        self.options.values()
    }
}

/// V3: the text a Lua value gives for an option, or nothing when the option ignores that value.
fn lua_value_text(def: &OptionDef, value: &LuaValue) -> Option<String> {
    match (def.kind, value) {
        (_, LuaValue::Nil | LuaValue::Table(_)) => None,
        (OptionKind::Boolean, LuaValue::Boolean(b)) => Some(b.to_string()),
        (OptionKind::Boolean, LuaValue::Number(n)) => Some((*n != 0.0).to_string()),
        (OptionKind::Boolean, LuaValue::Text(t)) => Some(t.clone()),
        (_, LuaValue::Boolean(b)) if def.kind == OptionKind::String => Some(b.to_string()),
        (_, LuaValue::Boolean(_)) => None,
        (_, LuaValue::Number(n)) => Some(double_text(*n)),
        (_, LuaValue::Text(t)) => Some(t.clone()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_the_apocalypse_values() {
        let options = SandboxOptions::new();
        assert_eq!(options.value_text("Zombies").as_deref(), Some("4"));
        assert_eq!(
            options
                .value_text("ZombieConfig.PopulationMultiplier")
                .as_deref(),
            Some("0.65")
        );
        assert_eq!(
            options.value_text("LootItemRemovalList").as_deref(),
            Some("")
        );
        assert_eq!(options.options().len(), 269);
    }

    #[test]
    fn lua_values_follow_the_per_type_conversion() {
        let mut options = SandboxOptions::new();
        options.set_lua_value("ZombieVoronoiNoise", &LuaValue::Number(0.0));
        assert_eq!(
            options.value_text("ZombieVoronoiNoise").as_deref(),
            Some("false")
        );
        options.set_lua_value("ZombieVoronoiNoise", &LuaValue::Number(2.0));
        assert_eq!(
            options.value_text("ZombieVoronoiNoise").as_deref(),
            Some("true")
        );
        options.set_lua_value("Zombies", &LuaValue::Boolean(true));
        assert_eq!(options.value_text("Zombies").as_deref(), Some("4"));
        options.set_lua_value("Zombies", &LuaValue::Number(2.9));
        assert_eq!(options.value_text("Zombies").as_deref(), Some("2"));
        options.set_lua_value("LootItemRemovalList", &LuaValue::Number(12.0));
        assert_eq!(
            options.value_text("LootItemRemovalList").as_deref(),
            Some("12.0")
        );
        options.set_lua_value("LootItemRemovalList", &LuaValue::Boolean(false));
        assert_eq!(
            options.value_text("LootItemRemovalList").as_deref(),
            Some("false")
        );
        options.set_lua_value("NoSuchOption", &LuaValue::Number(1.0));
    }
}
