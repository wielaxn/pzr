//! The legacy `recipe` script kind: only its ingredient lines are read (spec unused-kinds.md L7).

use crate::items::read_number;
use crate::script::{Block, Identity, ScriptObject, ScriptSwitches, trim_script};
use crate::small_kinds::SmallScript;

const KEEP_WORD: &str = "keep ";
const DESTROY_WORD: &str = "destroy ";
const NO_ITEMS_WORD: &str = "null";
const ITEM_LIST_SEPARATOR: char = '/';
const USE_SEPARATOR: char = ';';
/// A line holding a colon is an old `Key:Value` line (`Result:`, `Time:`, ...), which this reader does not read.
const KEY_LINE_MARK: char = ':';
/// L7: the numbers every legacy recipe reports.
pub const LEGACY_HEAT: f32 = 0.0;
pub const LEGACY_STATION_MULTIPLIER: f32 = 0.25;

/// One ingredient line.
#[derive(Debug, Clone, PartialEq)]
pub struct LegacySource {
    pub items: Vec<String>,
    pub count: f32,
    pub use_amount: f32,
    pub keep: bool,
    pub destroy: bool,
}

/// A recipe written in the Build 41 style: sources only, no result.
#[derive(Debug, Clone, PartialEq)]
pub struct LegacyRecipe {
    pub identity: Identity,
    pub switches: ScriptSwitches,
    pub sources: Vec<LegacySource>,
}

impl ScriptObject for LegacyRecipe {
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

impl SmallScript for LegacyRecipe {
    const KIND: &'static str = "recipe";

    fn new(module: &str, name: &str) -> LegacyRecipe {
        LegacyRecipe {
            identity: Identity::new(module, name),
            switches: ScriptSwitches::default(),
            sources: Vec::new(),
        }
    }

    /// L7: a repeated definition appends more sources.
    fn apply_block(&mut self, block: &Block<'_>) -> Result<(), String> {
        for line in block.entries().map(trim_script).filter(|l| !l.is_empty()) {
            if line.contains(KEY_LINE_MARK) {
                continue;
            }
            if let Some(source) = read_source(line)? {
                self.sources.push(source);
            }
        }
        Ok(())
    }
}

impl LegacyRecipe {
    /// `getNumberOfNeededItem`: the sum of the counts.
    pub fn needed_item_count(&self) -> f32 {
        self.sources.iter().map(|s| s.count).sum()
    }
}

/// L7, in the order the line is read: `= count`, `keep `, `;use`, `destroy `, then the items. A line with no
/// item part adds nothing.
fn read_source(line: &str) -> Result<Option<LegacySource>, String> {
    let mut source = LegacySource {
        items: Vec::new(),
        count: 1.0,
        use_amount: 0.0,
        keep: false,
        destroy: false,
    };
    let mut rest = line;
    if let Some((before, count)) = rest.split_once('=') {
        source.count = number(count)?;
        rest = before;
    }
    rest = trim_script(rest);
    if let Some(after) = rest.strip_prefix(KEEP_WORD) {
        source.keep = true;
        rest = trim_script(after);
    }
    if let Some((before, use_amount)) = rest.split_once(USE_SEPARATOR) {
        source.use_amount = number(use_amount)?;
        rest = trim_script(before);
    }
    if let Some(after) = rest.strip_prefix(DESTROY_WORD) {
        source.destroy = true;
        rest = trim_script(after);
    }
    if rest.is_empty() {
        return Ok(None);
    }
    if rest != NO_ITEMS_WORD {
        source.items = rest
            .split(ITEM_LIST_SEPARATOR)
            .map(|item| trim_script(item).to_owned())
            .collect();
    }
    Ok(Some(source))
}

fn number(text: &str) -> Result<f32, String> {
    read_number(trim_script(text)).ok_or_else(|| format!("{text} is not a number"))
}
