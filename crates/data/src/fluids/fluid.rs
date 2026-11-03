//! One `fluid` block applied onto a fluid definition (spec fluids.md F1 to F10).

use crate::items::read_number;
use crate::script::{Block, DefinitionOrigin, Identity, Part, split_at_first_equals, trim_script};

use super::names::{
    DEFAULT_FLUID_COLOUR, FLUID_PROPERTY_KEYS, Rgb, built_in_fluid, category_index, named_colour,
    poison_effect_index,
};

/// F8 defaults.
const DEFAULT_POISON_MIN_AMOUNT: f32 = 1.0;
const DEFAULT_POISON_DILUTE_RATIO: f32 = 0.0;
/// Separator of names in blend list entries (F9).
const NAME_SEPARATOR: char = '/';

/// A blend list (white or black list) of a fluid (F9).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BlendFilter {
    /// Category positions in the fixed order (F5), without repeats.
    pub categories: Vec<usize>,
    /// Fluid names as listed, without repeats.
    pub fluids: Vec<String>,
    /// Category names that are not fluid categories (they stop the world from starting, F9).
    pub unknown_categories: Vec<String>,
}

/// A fluid definition merged from its blocks (F10).
#[derive(Debug, Clone, PartialEq)]
pub struct FluidDefinition {
    pub identity: Identity,
    /// The `DisplayName` text (a translation key or the name itself).
    pub display_name_key: Option<String>,
    pub colour: Rgb,
    /// The named colour, when `ColorReference` was given; it wins over the colour keys (F4).
    pub colour_reference: Option<String>,
    /// Category positions in the fixed order (F5).
    pub categories: Vec<usize>,
    /// The 14 property values as read, in `FLUID_PROPERTY_KEYS` order (F6).
    pub properties: [f32; 14],
    /// Position in `POISON_EFFECTS` (F8).
    pub poison_effect: usize,
    pub poison_min_amount: f32,
    pub poison_dilute_ratio: f32,
    pub blend_whitelist: Option<BlendFilter>,
    pub blend_blacklist: Option<BlendFilter>,
}

/// Why a fluid block removes its fluid.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FluidRejection(pub String);

impl FluidDefinition {
    /// A fluid with no definition applied yet.
    pub fn new(module: &str, name: &str) -> FluidDefinition {
        FluidDefinition {
            identity: Identity::new(module, name),
            display_name_key: None,
            colour: DEFAULT_FLUID_COLOUR,
            colour_reference: None,
            categories: Vec::new(),
            properties: [0.0; 14],
            poison_effect: 0,
            poison_min_amount: DEFAULT_POISON_MIN_AMOUNT,
            poison_dilute_ratio: DEFAULT_POISON_DILUTE_RATIO,
            blend_whitelist: None,
            blend_blacklist: None,
        }
    }

    /// The built-in type, when the name is a built-in fluid name (F2).
    pub fn built_in_type(&self) -> Option<&'static str> {
        built_in_fluid(&self.identity.name)
    }

    /// The colour shown: the named colour, else the colour keys over the default (F4).
    pub fn shown_colour(&self) -> Rgb {
        self.colour_reference
            .as_deref()
            .and_then(named_colour)
            .unwrap_or(self.colour)
    }

    /// F7: some property differs from 0.
    pub fn has_properties(&self) -> bool {
        self.properties.iter().any(|&p| p != 0.0)
    }

    /// Applies one block onto the fluid, entry by entry (F1, F10).
    pub fn apply_block(
        &mut self,
        block: &Block<'_>,
        origin: DefinitionOrigin<'_>,
    ) -> Result<(), FluidRejection> {
        self.identity.add_definition(origin, block.text);
        for part in &block.parts {
            match part {
                Part::Entry(piece) => self.apply_key(piece)?,
                Part::Block(nested) => self.apply_nested_block(nested)?,
            }
        }
        Ok(())
    }

    /// F3.
    fn apply_key(&mut self, piece: &str) -> Result<(), FluidRejection> {
        let Some((key, value)) = split_at_first_equals(piece) else {
            return Ok(());
        };
        match key.to_ascii_lowercase().as_str() {
            "displayname" => self.display_name_key = Some(value.to_owned()),
            "colorreference" => self.colour_reference = Some(value.to_owned()),
            "color" => self.apply_colour_triple(value)?,
            "r" => self.colour.0[0] = number(key, value)?,
            "g" => self.colour.0[1] = number(key, value)?,
            "b" => self.colour.0[2] = number(key, value)?,
            _ => {}
        }
        Ok(())
    }

    /// F3: `<r>:<g>:<b>`; another number of parts is ignored.
    fn apply_colour_triple(&mut self, value: &str) -> Result<(), FluidRejection> {
        let parts: Vec<&str> = value.split(':').collect();
        if let [r, g, b] = parts[..] {
            self.colour = Rgb([
                number("color", r)?,
                number("color", g)?,
                number("color", b)?,
            ]);
        }
        Ok(())
    }

    fn apply_nested_block(&mut self, nested: &Block<'_>) -> Result<(), FluidRejection> {
        match nested.kind().to_ascii_lowercase().as_str() {
            "categories" => self.add_categories(nested),
            "properties" => self.set_properties(nested),
            "poison" => self.set_poison(nested),
            "blendwhitelist" => {
                self.blend_whitelist = Some(blend_filter(nested));
                Ok(())
            }
            "blendblacklist" => {
                self.blend_blacklist = Some(blend_filter(nested));
                Ok(())
            }
            _ => Ok(()),
        }
    }

    /// F5: bare words, each a known category; an unknown one removes the fluid.
    fn add_categories(&mut self, block: &Block<'_>) -> Result<(), FluidRejection> {
        for word in bare_words(block) {
            let index = category_index(word)
                .ok_or_else(|| FluidRejection(format!("unknown category {word}")))?;
            if !self.categories.contains(&index) {
                self.categories.push(index);
            }
        }
        self.categories.sort_unstable();
        Ok(())
    }

    /// F6: known keys ignoring case, each a float; unknown keys are ignored.
    fn set_properties(&mut self, block: &Block<'_>) -> Result<(), FluidRejection> {
        for (key, value) in block.entries().filter_map(split_at_first_equals) {
            if let Some(index) = FLUID_PROPERTY_KEYS
                .iter()
                .position(|k| k.eq_ignore_ascii_case(key))
            {
                self.properties[index] = number(key, value)?;
            }
        }
        Ok(())
    }

    /// F8.
    fn set_poison(&mut self, block: &Block<'_>) -> Result<(), FluidRejection> {
        for (key, value) in block.entries().filter_map(split_at_first_equals) {
            match key.to_ascii_lowercase().as_str() {
                "maxeffect" => {
                    self.poison_effect = poison_effect_index(value)
                        .ok_or_else(|| FluidRejection(format!("unknown poison effect {value}")))?;
                }
                "minamount" => self.poison_min_amount = number(key, value)?,
                "diluteratio" => self.poison_dilute_ratio = number(key, value)?,
                _ => {}
            }
        }
        Ok(())
    }
}

fn number(key: &str, value: &str) -> Result<f32, FluidRejection> {
    read_number(value).ok_or_else(|| FluidRejection(format!("{key} = {value} is not a number")))
}

/// Entries without `=`, trimmed (F5, F9).
fn bare_words<'b, 't>(block: &'b Block<'t>) -> impl Iterator<Item = &'t str> + 'b {
    block
        .entries()
        .filter(|piece| !piece.contains('='))
        .map(trim_script)
        .filter(|word| !word.is_empty())
}

/// F9: names from `fluid =`/`category =` entries and nested `fluids`/`categories` blocks, split at `/`.
pub(crate) fn blend_filter(block: &Block<'_>) -> BlendFilter {
    let mut filter = BlendFilter::default();
    add_block_to_filter(&mut filter, block);
    filter
}

/// F9 contents of one block added to a filter (item-derived-properties C5a: a later block adds to the same filter).
pub(crate) fn add_block_to_filter(filter: &mut BlendFilter, block: &Block<'_>) {
    for (key, value) in block.entries().filter_map(split_at_first_equals) {
        match key.to_ascii_lowercase().as_str() {
            "fluid" => add_fluid_names(filter, value),
            "category" => add_category_names(filter, value),
            _ => {}
        }
    }
    for nested in block.children() {
        match nested.kind().to_ascii_lowercase().as_str() {
            "fluids" => bare_words(nested).for_each(|w| add_fluid_names(filter, w)),
            "categories" => bare_words(nested).for_each(|w| add_category_names(filter, w)),
            _ => {}
        }
    }
    filter.categories.sort_unstable();
}

fn split_names(text: &str) -> impl Iterator<Item = &str> {
    text.split(NAME_SEPARATOR)
        .map(trim_script)
        .filter(|n| !n.is_empty())
}

fn add_fluid_names(filter: &mut BlendFilter, text: &str) {
    for name in split_names(text) {
        if !filter.fluids.iter().any(|f| f == name) {
            filter.fluids.push(name.to_owned());
        }
    }
}

/// Unknown categories are a world-loading error (F9); they are kept apart so the world start can report them.
fn add_category_names(filter: &mut BlendFilter, text: &str) {
    for name in split_names(text) {
        match category_index(name) {
            Some(index) if !filter.categories.contains(&index) => filter.categories.push(index),
            Some(_) => {}
            None => filter.unknown_categories.push(name.to_owned()),
        }
    }
}
