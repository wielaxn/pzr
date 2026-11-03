//! The crafting components: `CraftBench` and the logic components that run recipes (spec entity-components.md
//! C4 to C6).

use crate::script::{Block, nested_entries, split_list, trim_script};

use super::tag_query::TagQuery;

/// C5: the resource channel names, compared exactly.
pub const RESOURCE_CHANNELS: [&str; 9] = [
    "NO_CHANNEL",
    "Channel_Red",
    "Channel_Yellow",
    "Channel_Blue",
    "Channel_Orange",
    "Channel_Green",
    "Channel_Purple",
    "Channel_Cyan",
    "Channel_Magenta",
];

/// C5: a bench: the recipes it offers and the channels its fluid and energy inputs use.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CraftBench {
    /// None until a non-blank `Recipes` entry is read. A bench without one stops the world (N6).
    pub recipes: Option<TagQuery>,
    pub fluid_input_channels: Vec<String>,
    pub energy_input_channels: Vec<String>,
}

impl CraftBench {
    /// C5: an unknown channel name (including a different case) is an error.
    pub fn apply_block(&mut self, block: &Block<'_>) -> Result<(), String> {
        for (key, value) in nested_entries(block).filter(|(_, value)| !value.is_empty()) {
            match key.to_ascii_lowercase().as_str() {
                "recipes" => self.recipes = Some(TagQuery::parse(value)),
                "fluidinputchannels" => self.fluid_input_channels = read_channels(value)?,
                "energyinputchannels" => self.energy_input_channels = read_channels(value)?,
                _ => {}
            }
        }
        Ok(())
    }
}

/// C5: a `;` list of channel names, each trimmed; a set, so a name listed twice counts once.
fn read_channels(value: &str) -> Result<Vec<String>, String> {
    let mut channels: Vec<String> = Vec::new();
    for piece in split_list(value).into_iter().map(trim_script) {
        if !RESOURCE_CHANNELS.contains(&piece) {
            return Err(format!("{piece} is not a resource channel"));
        }
        if !channels.iter().any(|c| c == piece) {
            channels.push(piece.to_owned());
        }
    }
    Ok(channels)
}

/// C4: how a logic component starts its work.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StartMode {
    Manual,
    Automatic,
    Passive,
}

impl StartMode {
    /// C4: exactly `Manual`, `Automatic` or `Passive`.
    fn parse(text: &str) -> Option<StartMode> {
        match text {
            "Manual" => Some(StartMode::Manual),
            "Automatic" => Some(StartMode::Automatic),
            "Passive" => Some(StartMode::Passive),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            StartMode::Manual => "Manual",
            StartMode::Automatic => "Automatic",
            StartMode::Passive => "Passive",
        }
    }
}

/// C1: the logic components that read keys like C4.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogicKind {
    CraftLogic,
    DryingCraftLogic,
    FurnaceLogic,
    DryingLogic,
    MashingLogic,
}

impl LogicKind {
    pub fn from_name(name: &str) -> Option<LogicKind> {
        match name {
            "CraftLogic" => Some(LogicKind::CraftLogic),
            "DryingCraftLogic" => Some(LogicKind::DryingCraftLogic),
            "FurnaceLogic" => Some(LogicKind::FurnaceLogic),
            "DryingLogic" => Some(LogicKind::DryingLogic),
            "MashingLogic" => Some(LogicKind::MashingLogic),
            _ => None,
        }
    }

    /// The key that holds the recipe tag query.
    fn recipes_key(self) -> &'static str {
        match self {
            LogicKind::CraftLogic | LogicKind::DryingCraftLogic => "recipes",
            LogicKind::FurnaceLogic => "furnacerecipes",
            LogicKind::DryingLogic => "dryingrecipes",
            LogicKind::MashingLogic => "recipes",
        }
    }
}

/// C4: the keys of a logic component. Keys compare ignoring case; a non-empty key and value are needed.
#[derive(Debug, Clone, PartialEq)]
pub struct LogicComponent {
    pub kind: LogicKind,
    pub recipes: Option<TagQuery>,
    pub fuel_recipes: Option<TagQuery>,
    pub start_mode: StartMode,
    pub input_group: Option<String>,
    pub output_group: Option<String>,
    pub fuel_input_group: Option<String>,
    pub fuel_output_group: Option<String>,
    pub action_anim: Option<String>,
    pub fluid_id: Option<String>,
}

impl LogicComponent {
    pub fn new(kind: LogicKind) -> LogicComponent {
        LogicComponent {
            kind,
            recipes: None,
            fuel_recipes: None,
            start_mode: StartMode::Manual,
            input_group: None,
            output_group: None,
            fuel_input_group: None,
            fuel_output_group: None,
            action_anim: None,
            fluid_id: None,
        }
    }

    /// C4: a repeated block merges. Another start mode text, `manual` included, is an error. A `craftProcessor`
    /// child is deprecated and ignored.
    pub fn apply_block(&mut self, block: &Block<'_>) -> Result<(), String> {
        let recipes_key = self.kind.recipes_key();
        for (key, value) in nested_entries(block).filter(|(_, value)| !value.is_empty()) {
            let key = key.to_ascii_lowercase();
            let text = || Some(value.to_owned());
            if key == recipes_key {
                self.recipes = Some(TagQuery::parse(value));
                continue;
            }
            match key.as_str() {
                "fuelrecipes" => self.fuel_recipes = Some(TagQuery::parse(value)),
                "startmode" => {
                    self.start_mode = StartMode::parse(value)
                        .ok_or_else(|| format!("{value} is not a start mode"))?;
                }
                "inputgroup" => self.input_group = text(),
                "outputgroup" => self.output_group = text(),
                "fuelinputgroup" => self.fuel_input_group = text(),
                "fueloutputgroup" => self.fuel_output_group = text(),
                "actionanim" => self.action_anim = text(),
                "fluidid" => self.fluid_id = text(),
                _ => {}
            }
        }
        Ok(())
    }
}
