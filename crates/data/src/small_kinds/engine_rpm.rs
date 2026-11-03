//! Vehicle engine RPM table scripts (spec small-kinds.md R1). Source only except the name.

use crate::items::{read_integer, read_number};
use crate::script::{Block, Identity, ScriptObject, ScriptSwitches, nested_entries};

use super::SmallScript;

/// R1: the key (upper case) that holds the table's format version.
const VERSION_KEY: &str = "VERSION";
/// R1: the format versions a script may name.
const SUPPORTED_VERSIONS: [i32; 2] = [0, 1];
/// R1: the most `data` blocks a table may have.
const MAX_STAGES: usize = 8;
const STAGE_KIND: &str = "data";

/// The engine speeds at which one gear changes and where the engine falls to after the change.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EngineRpmStage {
    pub gear_change: f32,
    pub after_gear_change: f32,
}

/// The engine sound table a vehicle names with `engineRPMType`.
#[derive(Debug, Clone, PartialEq)]
pub struct EngineRpmTable {
    pub identity: Identity,
    pub switches: ScriptSwitches,
    pub version: Option<i32>,
    pub stages: Vec<EngineRpmStage>,
}

impl ScriptObject for EngineRpmTable {
    fn identity(&self) -> &Identity {
        &self.identity
    }
    fn identity_mut(&mut self) -> &mut Identity {
        &mut self.identity
    }
    fn switches(&self) -> ScriptSwitches {
        self.switches
    }
}

impl SmallScript for EngineRpmTable {
    const KIND: &'static str = "vehicleEngineRPM";

    fn new(module: &str, name: &str) -> EngineRpmTable {
        EngineRpmTable {
            identity: Identity::new(module, name),
            switches: ScriptSwitches::default(),
            version: None,
            stages: Vec::new(),
        }
    }

    /// R1: a version other than 0 or 1, a block that is not `data`, a ninth `data` block, a key other than the
    /// two stage keys or a block inside a stage drops the script.
    fn apply_block(&mut self, block: &Block<'_>) -> Result<(), String> {
        self.version = None;
        self.stages.clear();
        for (key, value) in nested_entries(block) {
            if self.switches.apply(key, value) {
                continue;
            }
            if key == VERSION_KEY {
                self.version = Some(read_version(value)?);
            }
        }
        for child in block.children() {
            if child.kind() != STAGE_KIND || self.stages.len() == MAX_STAGES {
                return Err(format!(
                    "`{}` is not a usable block of an engine RPM table",
                    child.header
                ));
            }
            self.stages.push(read_stage(child)?);
        }
        Ok(())
    }
}

fn read_version(value: &str) -> Result<i32, String> {
    read_integer(value)
        .filter(|version| SUPPORTED_VERSIONS.contains(version))
        .ok_or_else(|| format!("VERSION = {value} is not 0 or 1"))
}

/// R1: `gearChange` and `afterGearChange` (any case) are numbers, 0 when unreadable; nothing else is allowed.
fn read_stage(block: &Block<'_>) -> Result<EngineRpmStage, String> {
    if block.children().next().is_some() {
        return Err("a data block holds a block".to_owned());
    }
    let mut stage = EngineRpmStage {
        gear_change: 0.0,
        after_gear_change: 0.0,
    };
    for (key, value) in nested_entries(block) {
        let number = read_number(value).unwrap_or(0.0);
        match key.to_ascii_lowercase().as_str() {
            "gearchange" => stage.gear_change = number,
            "aftergearchange" => stage.after_gear_change = number,
            _ => return Err(format!("`{key}` is not a key of a data block")),
        }
    }
    Ok(stage)
}
