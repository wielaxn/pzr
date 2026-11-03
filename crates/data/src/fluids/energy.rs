//! One `energy` block applied onto an energy definition (spec fluids.md E1).

use crate::items::read_number;
use crate::script::{Block, DefinitionOrigin, Identity, split_at_first_equals};

use super::names::{Rgb, built_in_energy};

/// An energy definition merged from its blocks.
#[derive(Debug, Clone, PartialEq)]
pub struct EnergyDefinition {
    pub identity: Identity,
    /// The `DisplayName` text (a translation key or the name itself).
    pub display_name_key: Option<String>,
    /// E1: starts white; `Color` with three parts sets all, `r`, `g`, `b` one each.
    pub colour: Rgb,
}

impl EnergyDefinition {
    /// An energy with no definition applied yet.
    pub fn new(module: &str, name: &str) -> EnergyDefinition {
        EnergyDefinition {
            identity: Identity::new(module, name),
            display_name_key: None,
            colour: DEFAULT_ENERGY_COLOUR,
        }
    }

    /// The built-in type, when the name is a built-in energy name.
    pub fn built_in_type(&self) -> Option<&'static str> {
        built_in_energy(&self.identity.name)
    }

    /// Applies one block; keys compare ignoring case, textures are not read on the server.
    pub fn apply_block(&mut self, block: &Block<'_>, origin: DefinitionOrigin<'_>) {
        self.identity.add_definition(origin, block.text);
        for (key, value) in block.entries().filter_map(split_at_first_equals) {
            match key.to_ascii_lowercase().as_str() {
                "displayname" => self.display_name_key = Some(value.to_owned()),
                "color" => self.colour = colour_triple(value).unwrap_or(self.colour),
                "r" => self.set_channel(0, value),
                "g" => self.set_channel(1, value),
                "b" => self.set_channel(2, value),
                _ => {}
            }
        }
    }
}

impl EnergyDefinition {
    /// E1: one colour component; a value that does not read changes nothing.
    fn set_channel(&mut self, channel: usize, value: &str) {
        if let Some(number) = read_number(value) {
            self.colour.0[channel] = number;
        }
    }
}

/// E1: the colour of an energy without colour keys.
const DEFAULT_ENERGY_COLOUR: Rgb = Rgb([1.0, 1.0, 1.0]);

fn colour_triple(value: &str) -> Option<Rgb> {
    let parts: Vec<f32> = value.split(':').map(read_number).collect::<Option<_>>()?;
    match parts[..] {
        [r, g, b] => Some(Rgb([r, g, b])),
        _ => None,
    }
}
