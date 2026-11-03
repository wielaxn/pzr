//! The client options file `options.ini`: the 157-key table, how a read treats each value, and the file the game
//! writes back. spec: data.options.client.001.

use super::ini::read_ini;
use super::java_text::{double_text, parse_decimal, parse_whole};

const CLIENT_TABLE: &str = include_str!("../../../../spec/data/client-options.tsv");

/// The version word of the file (I1).
const VERSION_WORD: &str = "version";
/// The current file version (I1).
pub const CLIENT_FILE_VERSION: i64 = 8;
/// Files below this version read two options as false (I3).
const WIND_AND_COMPRESSION_FIXED_IN: i64 = 8;
const OPTIONS_RESET_BY_OLD_FILES: [&str; 2] = ["textureCompression", "doWindSpriteEffects"];
/// Uncapped frame rate is not kept; reading it as true gives the capped rate (I4).
const UNCAPPED_FPS: &str = "uncappedFPS";
const FRAME_RATE: &str = "frameRate";
const CAPPED_FRAME_RATE: i64 = 60;
/// Options only written on macOS (C1).
const MACOS_ONLY_OPTIONS: [&str; 2] = [
    "macosIgnoreMouseWheelAcceleration",
    "macosMapHorizontalMouseWheelToVertical",
];
/// The controller key holds one line per guid (I6).
const CONTROLLER_KEY: &str = "controller";
/// The zoom list has no default in the table (C6); a fresh file gets these levels.
const ZOOM_LEVELS_KEY: &str = "zoomLevels2x";
const FRESH_FILE_ZOOM_LEVELS: &str = "50;75;125;150;175;200";
/// The key holding the interface language; empty after a read means the system language (C7).
const LANGUAGE_KEY: &str = "language";
/// Colors have three channels and a missing channel is 1.0 (C5).
const COLOR_CHANNELS: usize = 3;
const MISSING_COLOR_CHANNEL: f64 = 1.0;
/// Per-player flag lists have four slots (C5).
const PLAYER_SLOTS: usize = 4;
/// Zoom level limits (C5).
const ZOOM_LEVEL_RANGE: (i64, i64) = (25, 250);

/// How an option's text is read.
#[derive(Debug, Clone, PartialEq)]
pub enum ClientKind {
    Boolean,
    Integer {
        min: i64,
        max: i64,
    },
    Double {
        min: f64,
        max: f64,
    },
    /// Text, optionally limited to a word list (C3).
    Text {
        allowed: Vec<String>,
    },
    /// Three numbers 0 to 1 (C5).
    Color,
    /// Four booleans (C5).
    PlayerFlags,
    /// Whole numbers 25 to 250 separated by `;` (C5).
    ZoomLevels,
    /// Guids, one line each (I6).
    Controllers,
}

/// One key of the table.
#[derive(Debug, Clone, PartialEq)]
pub struct ClientOptionDef {
    pub name: String,
    pub kind: ClientKind,
    pub default: String,
    /// Position in the Lua-visible list, absent for options that exist only in the file.
    pub list_index: Option<usize>,
}

/// The client options with their current values (as canonical text).
#[derive(Debug, Clone)]
pub struct ClientOptions {
    defs: Vec<ClientOptionDef>,
    values: Vec<String>,
}

impl Default for ClientOptions {
    fn default() -> Self {
        ClientOptions::new()
    }
}

impl ClientOptions {
    /// The options at their defaults (the zoom list empty, as a read of a file lacking it gives, C6).
    pub fn new() -> ClientOptions {
        let defs = client_option_defs();
        let values = defs
            .iter()
            .map(|def| {
                if def.name == ZOOM_LEVELS_KEY {
                    return String::new();
                }
                canonical_value(&def.kind, &def.default).unwrap_or_else(|| def.default.clone())
            })
            .collect();
        ClientOptions { defs, values }
    }

    /// The definitions in table order.
    pub fn defs(&self) -> &[ClientOptionDef] {
        &self.defs
    }

    /// The current value text of a key.
    pub fn value(&self, name: &str) -> Option<&str> {
        let index = self.defs.iter().position(|d| d.name == name)?;
        Some(&self.values[index])
    }

    /// C4, C5: sets a key from text; a rejected text keeps the earlier value. Returns whether it was accepted.
    pub fn set_text(&mut self, name: &str, text: &str) -> bool {
        let Some(index) = self.defs.iter().position(|d| d.name == name) else {
            return false;
        };
        match canonical_value(&self.defs[index].kind, text) {
            Some(value) => {
                self.values[index] = value;
                true
            }
            None => false,
        }
    }

    /// I1 to I4, C7: reads a file. An empty key anywhere fails the read; nothing is applied then. An empty
    /// language becomes the system language (given as its lower case code) in upper case.
    pub fn read_ini_text(&mut self, text: &str, system_language: &str) -> bool {
        let Ok(file) = read_ini(text, VERSION_WORD) else {
            return false;
        };
        let version = file.version.as_deref().and_then(parse_whole).unwrap_or(0);
        self.set_text(UNCAPPED_FPS, "true");
        for (key, value) in &file.entries {
            self.set_text(key, value);
        }
        if version < WIND_AND_COMPRESSION_FIXED_IN {
            for name in OPTIONS_RESET_BY_OLD_FILES {
                self.set_text(name, "false");
            }
        }
        self.cap_frame_rate();
        self.fill_language(system_language);
        true
    }

    /// C7: an empty language is replaced by the system language in upper case.
    fn fill_language(&mut self, system_language: &str) {
        if self.value(LANGUAGE_KEY) == Some("") {
            self.set_text(LANGUAGE_KEY, &system_language.to_uppercase());
        }
    }

    /// I4: a file without `uncappedFPS` counts as uncapped (set before the lines are applied), and uncapped frame
    /// rate becomes the capped rate, whatever `frameRate` said.
    fn cap_frame_rate(&mut self) {
        if self.value(UNCAPPED_FPS) == Some("true") {
            self.set_text(UNCAPPED_FPS, "false");
            self.set_text(FRAME_RATE, &CAPPED_FRAME_RATE.to_string());
        }
    }

    /// I5, I6: the file as the game rewrites it: `version=8`, then the keys in alphabetical order ignoring letter
    /// case, a line per controller, no blank lines, no line end after the last.
    pub fn to_ini_text(&self) -> String {
        let mut lines = vec![format!("{VERSION_WORD}={CLIENT_FILE_VERSION}")];
        let mut keys: Vec<usize> = (0..self.defs.len())
            .filter(|&i| !MACOS_ONLY_OPTIONS.contains(&self.defs[i].name.as_str()))
            .collect();
        keys.sort_by_key(|&i| self.defs[i].name.to_lowercase());
        for index in keys {
            self.push_lines(index, &mut lines);
        }
        lines.join("\n")
    }

    fn push_lines(&self, index: usize, lines: &mut Vec<String>) {
        let name = &self.defs[index].name;
        if name == CONTROLLER_KEY {
            for guid in self.values[index].split(',').filter(|g| !g.is_empty()) {
                lines.push(format!("{name}={guid}"));
            }
        } else {
            lines.push(format!("{name}={}", self.values[index]));
        }
    }

    /// C6: the file a game writes when it finds no `options.ini`: the defaults and the fresh zoom levels.
    pub fn fresh_file_text(system_language: &str) -> String {
        let mut options = ClientOptions::new();
        options.set_text(ZOOM_LEVELS_KEY, FRESH_FILE_ZOOM_LEVELS);
        options.fill_language(system_language);
        options.to_ini_text()
    }
}

/// The value text a kind stores for an input text, or nothing when the text is rejected.
fn canonical_value(kind: &ClientKind, text: &str) -> Option<String> {
    match kind {
        ClientKind::Boolean => boolean_word(text).map(|b| b.to_string()),
        ClientKind::Integer { min, max } => {
            let whole = parse_whole(text)?;
            (*min..=*max).contains(&whole).then(|| whole.to_string())
        }
        ClientKind::Double { min, max } => {
            let number = parse_decimal(text)?;
            (*min..=*max).contains(&number).then(|| double_text(number))
        }
        ClientKind::Text { allowed } => {
            (allowed.is_empty() || allowed.iter().any(|w| w == text)).then(|| text.to_owned())
        }
        ClientKind::Color => color_list(text),
        ClientKind::PlayerFlags => flag_list(text),
        ClientKind::ZoomLevels => zoom_list(text),
        ClientKind::Controllers => Some(text.to_owned()),
    }
}

fn boolean_word(text: &str) -> Option<bool> {
    match text.to_ascii_lowercase().as_str() {
        "true" | "1" => Some(true),
        "false" | "0" => Some(false),
        _ => None,
    }
}

/// C5: up to three numbers 0 to 1, filled up with 1.0; one bad element rejects the list.
fn color_list(text: &str) -> Option<String> {
    let mut channels = Vec::new();
    if !text.trim().is_empty() {
        for piece in text.split(',') {
            let channel = parse_decimal(piece)?;
            if !(0.0..=1.0).contains(&channel) {
                return None;
            }
            channels.push(channel);
        }
    }
    channels.truncate(COLOR_CHANNELS);
    channels.resize(COLOR_CHANNELS, MISSING_COLOR_CHANNEL);
    Some(
        channels
            .iter()
            .map(|c| double_text(*c))
            .collect::<Vec<_>>()
            .join(","),
    )
}

/// C5: booleans, one per player slot, padded with false.
fn flag_list(text: &str) -> Option<String> {
    let mut flags = Vec::new();
    if !text.trim().is_empty() {
        for piece in text.split(',') {
            flags.push(boolean_word(piece.trim())?);
        }
    }
    flags.truncate(PLAYER_SLOTS);
    flags.resize(PLAYER_SLOTS, false);
    Some(
        flags
            .iter()
            .map(bool::to_string)
            .collect::<Vec<_>>()
            .join(","),
    )
}

/// C5: whole numbers 25 to 250 separated by `;`; a blank text is an empty list.
fn zoom_list(text: &str) -> Option<String> {
    let mut levels = Vec::new();
    if !text.trim().is_empty() {
        for piece in text.split(';') {
            let level = parse_whole(piece)?;
            if !(ZOOM_LEVEL_RANGE.0..=ZOOM_LEVEL_RANGE.1).contains(&level) {
                return None;
            }
            levels.push(level.to_string());
        }
    }
    Some(levels.join(";"))
}

fn client_option_defs() -> Vec<ClientOptionDef> {
    CLIENT_TABLE
        .lines()
        .skip(1)
        .filter_map(client_row)
        .collect()
}

fn client_row(line: &str) -> Option<ClientOptionDef> {
    let cells: Vec<&str> = line.split('\t').collect();
    let [index, name, kind, default, min, max, allowed, _file_kind] = cells.get(..8)? else {
        return None;
    };
    Some(ClientOptionDef {
        name: (*name).to_owned(),
        kind: client_kind(name, kind, min, max, allowed)?,
        default: (*default).to_owned(),
        list_index: index.parse().ok(),
    })
}

fn client_kind(name: &str, kind: &str, min: &str, max: &str, allowed: &str) -> Option<ClientKind> {
    Some(match kind {
        "boolean" => ClientKind::Boolean,
        "integer" => ClientKind::Integer {
            min: min.parse().ok()?,
            max: max.parse().ok()?,
        },
        "double" => ClientKind::Double {
            min: min.parse().ok()?,
            max: max.parse().ok()?,
        },
        "string" => ClientKind::Text {
            allowed: allowed
                .split('|')
                .filter(|w| !w.is_empty())
                .map(str::to_owned)
                .collect(),
        },
        "array" => array_kind(name)?,
        _ => return None,
    })
}

fn array_kind(name: &str) -> Option<ClientKind> {
    match name {
        "autozoom" | "singleContextMenu" => Some(ClientKind::PlayerFlags),
        ZOOM_LEVELS_KEY => Some(ClientKind::ZoomLevels),
        CONTROLLER_KEY => Some(ClientKind::Controllers),
        _ if name.ends_with("Color") => Some(ClientKind::Color),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_table_has_157_keys_and_a_linux_file_154_plus_version() {
        let options = ClientOptions::new();
        assert_eq!(options.defs().len(), 157);
        let text = options.to_ini_text();
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(lines[0], "version=8");
        assert_eq!(lines.len(), 1 + 154);
        assert_eq!(lines[1], "3DGroundItem=true");
    }

    #[test]
    fn values_follow_the_word_list_range_and_array_rules() {
        let mut o = ClientOptions::new();
        let text = "version=8\nvsync=1\nzoom=yes\nsoundVolume=10.7\nambientVolume=abc\ncontextMenuFont=Huge\nchatFontSize=large\n\
                    chatFontSize=Large\ncycleContainerKey=ctrl\nautozoom=true,true\ntargetColor=1,0,0\nobjHighlightColor=0.1,0.2\n\
                    mpTextColor=0.5,0.5,2.0\nzoomLevels2x=30;60;300;40\ncontroller=guid1,guid2\n";
        assert!(o.read_ini_text(text, "en"));
        assert_eq!(o.value("vsync"), Some("true"));
        assert_eq!(o.value("zoom"), Some("true"));
        assert_eq!(o.value("soundVolume"), Some("10"));
        assert_eq!(o.value("contextMenuFont"), Some("Medium"));
        assert_eq!(o.value("chatFontSize"), Some("large"));
        assert_eq!(o.value("cycleContainerKey"), Some("shift"));
        assert_eq!(o.value("autozoom"), Some("true,true,false,false"));
        assert_eq!(o.value("targetColor"), Some("1.0,0.0,0.0"));
        assert_eq!(o.value("objHighlightColor"), Some("0.1,0.2,1.0"));
        assert_eq!(o.value("mpTextColor"), Some("1.0,1.0,1.0"));
        assert_eq!(o.value("zoomLevels2x"), Some(""));
        let written = o.to_ini_text();
        assert!(written.contains("controller=guid1\ncontroller=guid2\ncontrollerButtonStyle="));
    }

    #[test]
    fn a_file_without_uncapped_fps_reads_as_uncapped_and_gets_the_capped_rate() {
        let mut o = ClientOptions::new();
        o.read_ini_text("version=8\nframeRate=200\n", "en");
        assert_eq!(o.value("uncappedFPS"), Some("false"));
        assert_eq!(o.value("frameRate"), Some("60"));
    }

    #[test]
    fn old_files_reset_two_options_and_uncapped_frame_rate_becomes_sixty() {
        let mut o = ClientOptions::new();
        o.read_ini_text("version=7\ntextureCompression=true\ndoWindSpriteEffects=true\nuncappedFPS=true\nframeRate=200\n", "en");
        assert_eq!(o.value("textureCompression"), Some("false"));
        assert_eq!(o.value("doWindSpriteEffects"), Some("false"));
        assert_eq!(o.value("uncappedFPS"), Some("false"));
        assert_eq!(o.value("frameRate"), Some("60"));
        let mut o = ClientOptions::new();
        o.read_ini_text(
            "version=8\ntextureCompression=true\nuncappedFPS=false\nframeRate=200\n",
            "en",
        );
        assert_eq!(o.value("textureCompression"), Some("true"));
        assert_eq!(o.value("frameRate"), Some("200"));
    }

    #[test]
    fn keys_sort_ignoring_case_and_an_empty_key_fails_the_read() {
        let o = ClientOptions::new();
        let text = o.to_ini_text();
        let at = |name: &str| {
            text.lines()
                .position(|l| l.starts_with(&format!("{name}=")))
                .unwrap()
        };
        assert!(at("borderless") < at("bPerfReflections"));
        assert!(at("bPerfReflections") < at("celsius"));
        let mut o = ClientOptions::new();
        let before = o.value("celsius").map(str::to_owned);
        assert!(!o.read_ini_text("celsius=true\n=3\n", "en"));
        assert_eq!(o.value("celsius").map(str::to_owned), before);
    }

    #[test]
    fn a_fresh_file_carries_the_default_zoom_levels() {
        assert!(
            ClientOptions::fresh_file_text("en").ends_with("\nzoomLevels2x=50;75;125;150;175;200")
        );
    }
}
