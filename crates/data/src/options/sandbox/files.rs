//! The files that fill and record sandbox options: the server's `SandboxVars` Lua file, the shipped presets,
//! saved presets and the old zombie file. spec: data.options.sandbox.001 F1 to F10.

use std::collections::HashMap;

use crate::options::ini::read_ini;
use crate::options::java_text::double_text;
use crate::options::lua_data::{LuaKey, LuaTable, LuaValue, read_chunk};
use crate::options::option::{OptionDef, OptionKind, OptionValue};

use super::SANDBOX_FORMAT_VERSION;
use super::SandboxOptions;
use super::upgrade::{upgrade_value, version_from_text};

/// The global the server file assigns (F1).
const SANDBOX_GLOBAL: &str = "SandboxVars";
/// The key holding the file version inside the table (F5).
const VERSION_KEY: &str = "VERSION";
/// The version word of saved presets (F10).
const PRESET_VERSION_WORD: &str = "Version";
/// Saved presets of this version read short names inside `ZombieLore` as `ZombieLore.<name>` (F10).
const OLD_PRESET_VERSION: i64 = 1;
const OLD_PRESET_TABLE: &str = "ZombieLore";
/// Saved presets of the old version named two options differently (F10).
const RENAMED_IN_OLD_PRESETS: [(&str, &str); 2] = [
    ("WaterShutModifier", "WaterShut"),
    ("ElecShutModifier", "ElecShut"),
];
/// The table the old zombie file feeds (F6).
const ZOMBIE_CONFIG_TABLE: &str = "ZombieConfig";
/// Characters a saved preset's name may not contain (F10).
const FORBIDDEN_PRESET_NAME_CHARS: [char; 6] = ['/', '\\', ':', ';', '"', '.'];

/// F3: why the server file did not load. The server stops at start.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SandboxFileError {
    /// The file is not a Lua chunk of the data subset (syntax error).
    NotLua(String),
    /// The file assigns no `SandboxVars` table.
    NoSandboxVars,
    /// The table has a key that is not a text.
    KeyNotText,
}

/// The text constants of `defines.lua` that presets read (`tonumber(Name.Key)`), found as `Name.Key = "text"` lines.
#[derive(Debug, Clone, Default)]
pub struct PresetConstants {
    values: HashMap<String, String>,
}

impl PresetConstants {
    /// Collects the `Name.Key = "text"` lines of the constants file; everything else is ignored.
    pub fn from_defines_text(text: &str) -> PresetConstants {
        let mut values = HashMap::new();
        for line in text.lines() {
            let Some((path, value)) = line.split_once('=') else {
                continue;
            };
            let path = path.trim();
            let value = value.trim();
            if path.contains('.')
                && !path.contains(' ')
                && value.starts_with('"')
                && value.ends_with('"')
                && value.len() >= 2
            {
                values.insert(path.to_owned(), value[1..value.len() - 1].to_owned());
            }
        }
        PresetConstants { values }
    }

    fn get(&self, path: &str) -> Option<String> {
        self.values.get(path).cloned()
    }
}

impl SandboxOptions {
    /// F2, F3: loads the server's `SandboxVars` file text.
    pub fn load_server_file(&mut self, text: &str) -> Result<(), SandboxFileError> {
        let table = read_sandbox_table(text, &|_| None)?;
        let version = table.get(VERSION_KEY).map_or(0, |value| {
            version_from_text(&lua_value_to_text(value).unwrap_or_default())
        });
        self.apply_table(&table, Some(version));
        Ok(())
    }

    /// F9: loads a preset file's text onto the current values (use a fresh object for a preset to apply to
    /// defaults). The version key is ignored and no upgrades run.
    pub fn load_preset_file(
        &mut self,
        text: &str,
        constants: &PresetConstants,
    ) -> Result<(), SandboxFileError> {
        let resolve = |path: &str| constants.get(path);
        let chunk = read_chunk(text, &resolve).map_err(|e| SandboxFileError::NotLua(e.0))?;
        let Some(LuaValue::Table(table)) = chunk
            .returned
            .or_else(|| chunk.globals.get(SANDBOX_GLOBAL).cloned())
        else {
            return Err(SandboxFileError::NoSandboxVars);
        };
        self.apply_table(&table, None);
        Ok(())
    }

    /// F6: applies the old zombie file (`Name=value` lines naming `ZombieConfig` options by short name).
    pub fn apply_zombies_file(&mut self, text: &str) {
        let Ok(file) = read_ini(text, PRESET_VERSION_WORD) else {
            return;
        };
        for (key, value) in file.entries {
            let _ = self.set_text(&format!("{ZOMBIE_CONFIG_TABLE}.{key}"), &value);
        }
    }

    /// F10: loads a saved preset's text. Returns false when the file cannot be read (an empty name on a line).
    pub fn load_saved_preset(&mut self, text: &str) -> bool {
        let Ok(file) = read_ini(text, PRESET_VERSION_WORD) else {
            return false;
        };
        let version = file.version.as_deref().map_or(0, version_from_text);
        for (key, value) in &file.entries {
            let name = self.saved_preset_name(version, key);
            let value = upgrade_value(version, &name, value);
            let _ = self.set_text(&name, &value);
        }
        true
    }

    fn saved_preset_name(&self, version: i64, key: &str) -> String {
        if version != OLD_PRESET_VERSION {
            return key.to_owned();
        }
        if let Some((_, new)) = RENAMED_IN_OLD_PRESETS.iter().find(|(old, _)| *old == key) {
            return (*new).to_owned();
        }
        let inside_table = format!("{OLD_PRESET_TABLE}.{key}");
        if self.options().index_of(&inside_table).is_some() {
            return inside_table;
        }
        key.to_owned()
    }

    /// Sets options from a table: top-level entries by name, named tables by `Table.Name`. A version
    /// upgrades values read; `None` reads them as they are.
    fn apply_table(&mut self, table: &LuaTable, version: Option<i64>) {
        for (key, value) in &table.entries {
            let LuaKey::Name(name) = key else { continue };
            if is_version_key(name) {
                continue;
            }
            match value {
                LuaValue::Table(inner) => self.apply_named_table(name, inner, version),
                other => self.apply_entry(name, other, version),
            }
        }
    }

    fn apply_named_table(&mut self, table_name: &str, inner: &LuaTable, version: Option<i64>) {
        for (key, value) in &inner.entries {
            if let LuaKey::Name(short) = key {
                self.apply_entry(&format!("{table_name}.{short}"), value, version);
            }
        }
    }

    fn apply_entry(&mut self, name: &str, value: &LuaValue, version: Option<i64>) {
        let Some(mut text) = lua_value_to_text(value) else {
            return;
        };
        if let Some(version) = version {
            text = upgrade_value(version, name, &text);
        }
        let _ = self.set_text(name, &text);
    }
}

fn is_version_key(name: &str) -> bool {
    name == VERSION_KEY || name.eq_ignore_ascii_case(PRESET_VERSION_WORD)
}

fn read_sandbox_table(
    text: &str,
    resolve: &dyn Fn(&str) -> Option<String>,
) -> Result<LuaTable, SandboxFileError> {
    let chunk = read_chunk(text, resolve).map_err(|e| SandboxFileError::NotLua(e.0))?;
    let Some(LuaValue::Table(table)) = chunk.globals.get(SANDBOX_GLOBAL) else {
        return Err(SandboxFileError::NoSandboxVars);
    };
    if table
        .entries
        .iter()
        .any(|(key, _)| !matches!(key, LuaKey::Name(_)))
    {
        return Err(SandboxFileError::KeyNotText);
    }
    Ok(table.clone())
}

/// F2: a value as the text the option reader receives: booleans `true`/`false`, numbers in Java double text.
fn lua_value_to_text(value: &LuaValue) -> Option<String> {
    match value {
        LuaValue::Boolean(b) => Some(b.to_string()),
        LuaValue::Number(n) => Some(double_text(*n)),
        LuaValue::Text(t) => Some(t.clone()),
        LuaValue::Nil | LuaValue::Table(_) => None,
    }
}

impl SandboxOptions {
    /// F8: the server file as the game writes it after loading, without the comment lines (their text depends on
    /// the language). Top-level options come first, then each named table in order of first appearance.
    pub fn to_server_file_text(&self) -> String {
        let mut out =
            format!("{SANDBOX_GLOBAL} = {{\n    {VERSION_KEY} = {SANDBOX_FORMAT_VERSION},\n");
        for (def, value) in self.defs().iter().zip(self.values()) {
            if def.table.is_none() {
                out.push_str(&format!(
                    "    {} = {},\n",
                    def.name,
                    lua_literal(def, value)
                ));
            }
        }
        for table in self.table_names() {
            out.push_str(&format!("    {table} = {{\n"));
            for (def, value) in self.defs().iter().zip(self.values()) {
                if def.table.as_deref() == Some(table.as_str()) {
                    out.push_str(&format!(
                        "        {} = {},\n",
                        def.short_name,
                        lua_literal(def, value)
                    ));
                }
            }
            out.push_str("    },\n");
        }
        out.push('}');
        out
    }

    fn table_names(&self) -> Vec<String> {
        let mut names: Vec<String> = Vec::new();
        for def in self.defs() {
            if let Some(table) = &def.table
                && !names.contains(table)
            {
                names.push(table.clone());
            }
        }
        names
    }

    /// F10: the saved preset text, without comment lines.
    pub fn to_saved_preset_text(&self) -> String {
        let mut blocks = vec![format!("{PRESET_VERSION_WORD}={SANDBOX_FORMAT_VERSION}")];
        for (def, value) in self.defs().iter().zip(self.values()) {
            blocks.push(format!("{}={}", def.name, value.text()));
        }
        blocks.join("\n\n")
    }
}

/// F10: whether a name can be used for a saved preset.
pub fn is_valid_preset_name(name: &str) -> bool {
    !name.is_empty() && !name.contains(FORBIDDEN_PRESET_NAME_CHARS)
}

/// F8: a value as a Lua literal.
fn lua_literal(def: &OptionDef, value: &OptionValue) -> String {
    match (def.kind, value) {
        (OptionKind::String | OptionKind::Text, OptionValue::Text(text)) => {
            format!("\"{}\"", text.replace('\\', "\\\\").replace('"', "\\\""))
        }
        _ => value.text(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn value(options: &SandboxOptions, name: &str) -> String {
        options.value_text(name).unwrap_or_default()
    }

    #[test]
    fn server_file_values_are_read_as_text_with_range_checks() {
        let mut o = SandboxOptions::new();
        o.load_server_file(
            "SandboxVars = {\n VERSION = 6,\n Zombies = 2,\n Distribution = 9,\n ZombieVoronoiNoise = 0,\n ZombieMigrate = \"0\",\n \
             DayLength = 5.9,\n StartMonth = \"abc\",\n LootItemRemovalList = 123,\n ZombieLore = { Speed = 1, Sight = 7, Nope = 1 },\n FogCycle = {},\n zombies = 1,\n}",
        )
        .unwrap();
        assert_eq!(value(&o, "Zombies"), "2");
        assert_eq!(value(&o, "Distribution"), "1");
        assert_eq!(value(&o, "ZombieVoronoiNoise"), "true");
        assert_eq!(value(&o, "ZombieMigrate"), "false");
        assert_eq!(value(&o, "DayLength"), "5");
        assert_eq!(value(&o, "StartMonth"), "7");
        assert_eq!(value(&o, "LootItemRemovalList"), "123.0");
        assert_eq!(value(&o, "ZombieLore.Speed"), "1");
        assert_eq!(value(&o, "ZombieLore.Sight"), "5");
    }

    #[test]
    fn older_file_versions_move_values_up() {
        let mut o = SandboxOptions::new();
        o.load_server_file("SandboxVars = { VERSION = 2, DayLength = 8, CarSpawnRate = 3 }")
            .unwrap();
        assert_eq!(value(&o, "DayLength"), "14");
        assert_eq!(value(&o, "CarSpawnRate"), "4");
        let mut o = SandboxOptions::new();
        o.load_server_file("SandboxVars = { VERSION = \"x\", CarSpawnRate = 3 }")
            .unwrap();
        assert_eq!(value(&o, "CarSpawnRate"), "4");
    }

    #[test]
    fn a_server_file_that_does_not_load_is_an_error() {
        let mut o = SandboxOptions::new();
        assert!(matches!(
            o.load_server_file("SandboxVars = {\n Zombies = 3,\n this is not lua"),
            Err(SandboxFileError::NotLua(_))
        ));
        assert_eq!(
            o.load_server_file("local x = 1"),
            Err(SandboxFileError::NoSandboxVars)
        );
        assert_eq!(
            o.load_server_file("SandboxVars = { VERSION = 6, Zombies = 3, [1] = 5 }"),
            Err(SandboxFileError::KeyNotText)
        );
        assert!(o.load_server_file("SandboxVars = {}").is_ok());
        assert_eq!(value(&o, "Zombies"), "4");
    }

    #[test]
    fn presets_ignore_the_version_and_read_constants() {
        let constants = PresetConstants::from_defines_text(
            "ZombiePopulationMultiplier = {}\nZombiePopulationMultiplier.VeryHigh = \"1.6\"\n",
        );
        let mut o = SandboxOptions::new();
        o.load_preset_file(
            "return { VERSION = 1, DayLength = 8, ZombieConfig = { PopulationMultiplier = tonumber(ZombiePopulationMultiplier.VeryHigh) }, Old = 3 }",
            &constants,
        )
        .unwrap();
        assert_eq!(value(&o, "DayLength"), "8");
        assert_eq!(value(&o, "ZombieConfig.PopulationMultiplier"), "1.6");
    }

    #[test]
    fn saved_presets_of_version_one_use_old_names_and_upgrade() {
        let mut o = SandboxOptions::new();
        let ok = o.load_saved_preset("Version=1\n# c\nSpeed=1\nWaterShutModifier=5\nDayLength=8\nCarSpawnRate=3\nRain=abc\nTemperature\n");
        assert!(ok);
        assert_eq!(value(&o, "ZombieLore.Speed"), "1");
        assert_eq!(value(&o, "WaterShut"), "5");
        assert_eq!(value(&o, "DayLength"), "14");
        assert_eq!(value(&o, "CarSpawnRate"), "4");
        assert!(!o.load_saved_preset("Zombies=2\n=3\n"));
    }

    #[test]
    fn old_zombie_file_sets_zombie_config_options() {
        let mut o = SandboxOptions::new();
        o.apply_zombies_file("PopulationMultiplier=1.7\nBogus=1\nRallyGroupSize=2000\n");
        assert_eq!(value(&o, "ZombieConfig.PopulationMultiplier"), "1.7");
    }

    #[test]
    fn written_file_reads_back_to_the_same_values() {
        let mut o = SandboxOptions::new();
        o.set_text("Zombies", "2").unwrap();
        o.set_text("LootItemRemovalList", "a\"b\\c").unwrap();
        let text = o.to_server_file_text();
        assert!(text.starts_with("SandboxVars = {\n    VERSION = 6,\n"));
        let mut back = SandboxOptions::new();
        back.load_server_file(&text).unwrap();
        assert_eq!(back.value_texts(), o.value_texts());
    }

    #[test]
    fn preset_names_cannot_hold_path_or_dot_characters() {
        for bad in ["", "a/b", "a\\b", "a:b", "a;b", "a\"b", "a.b"] {
            assert!(!is_valid_preset_name(bad), "{bad:?}");
        }
        assert!(is_valid_preset_name("with space"));
    }
}
