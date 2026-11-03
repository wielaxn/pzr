//! The `ContextMenuConfig` and `WallCoveringConfig` components (spec entity-components.md C7, C8).

use crate::items::read_integer;
use crate::script::{Block, nested_entries};

const CONTEXT_ENTRY_BLOCK: &str = "contextEntry";
/// C7: the time an entry takes when `time` is not given.
const DEFAULT_ENTRY_TIME: i32 = 5;
/// C8: the wall covering types (lower-camel text) and the sign numbers.
const WALL_COVERING_TYPES: [&str; 4] = ["paintThump", "paintSign", "plaster", "wallpaper"];
const SIGN_NUMBERS: [i32; 5] = [32, 33, 34, 35, 36];
const SIGN_SPRITE_PREFIX: &str = "constructedobjects_signs_01_";

/// One context menu entry (C7).
#[derive(Debug, Clone, PartialEq)]
pub struct ContextEntry {
    pub menu: Option<String>,
    pub icon: Option<String>,
    pub custom_submenu: Option<String>,
    pub custom_function: Option<String>,
    pub open_window: Option<String>,
    pub timed_action: Option<String>,
    pub extra_param: Option<String>,
    pub allow_distance: bool,
    pub time: i32,
}

impl ContextEntry {
    /// C7: keys ignore case; text as written (a blank value is the empty text); `time` must be an integer.
    fn read(block: &Block<'_>) -> Result<ContextEntry, String> {
        let mut entry = ContextEntry {
            menu: None,
            icon: None,
            custom_submenu: None,
            custom_function: None,
            open_window: None,
            timed_action: None,
            extra_param: None,
            allow_distance: false,
            time: DEFAULT_ENTRY_TIME,
        };
        for (key, value) in nested_entries(block) {
            let text = Some(value.to_owned());
            match key.to_ascii_lowercase().as_str() {
                "menu" => entry.menu = text,
                "icon" => entry.icon = text,
                "customsubmenu" => entry.custom_submenu = text,
                "customfunction" => entry.custom_function = text,
                "openwindow" => entry.open_window = text,
                "timedaction" => entry.timed_action = text,
                "extraparam" => entry.extra_param = text,
                "allowdistance" => entry.allow_distance = value.eq_ignore_ascii_case("true"),
                "time" => {
                    entry.time = read_integer(value)
                        .ok_or_else(|| format!("time = {value} is not an integer"))?;
                }
                _ => {}
            }
        }
        Ok(entry)
    }
}

/// C7: the menu entries of an entity.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ContextMenuConfig {
    pub entries: Vec<ContextEntry>,
}

impl ContextMenuConfig {
    /// C7: each `contextEntry` child adds an entry (an empty block adds an empty entry). A repeated block appends.
    pub fn apply_block(&mut self, block: &Block<'_>) -> Result<(), String> {
        for child in block
            .children()
            .filter(|c| c.kind().eq_ignore_ascii_case(CONTEXT_ENTRY_BLOCK))
        {
            self.entries.push(ContextEntry::read(child)?);
        }
        Ok(())
    }
}

/// C8: paint, plaster or wallpaper an entity puts on a wall.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct WallCoveringConfig {
    /// One of paintThump, paintSign, plaster, wallpaper in its lower-camel spelling.
    pub covering_type: Option<&'static str>,
    pub name: Option<String>,
    pub sign: Option<i32>,
}

impl WallCoveringConfig {
    /// C8: another type text, or a sign that is not 32 to 36, is an error.
    pub fn apply_block(&mut self, block: &Block<'_>) -> Result<(), String> {
        for (key, value) in nested_entries(block).filter(|(_, value)| !value.is_empty()) {
            match key.to_ascii_lowercase().as_str() {
                "type" => self.covering_type = Some(covering_type(value)?),
                "name" => self.name = Some(value.to_owned()),
                "sign" => self.sign = Some(sign_number(value)?),
                _ => {}
            }
        }
        Ok(())
    }

    /// `getSignSpriteName`: none without a sign.
    pub fn sign_sprite_name(&self) -> Option<String> {
        self.sign.map(|n| format!("{SIGN_SPRITE_PREFIX}{n}"))
    }
}

fn covering_type(value: &str) -> Result<&'static str, String> {
    WALL_COVERING_TYPES
        .iter()
        .copied()
        .find(|t| t.eq_ignore_ascii_case(value))
        .ok_or_else(|| format!("{value} is not a wall covering type"))
}

fn sign_number(value: &str) -> Result<i32, String> {
    read_integer(value)
        .filter(|n| SIGN_NUMBERS.contains(n))
        .ok_or_else(|| format!("sign = {value} is not a sign number"))
}
