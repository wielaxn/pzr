//! The fixed name lists of fluids and energies (spec fluids.md F2, F5, F6, F8, E1) and the measured colour table
//! (`spec/data/fluid-colors.tsv`, F4).

use std::collections::HashMap;
use std::sync::OnceLock;

/// F2: the built-in fluid types, in built-in order (also the order filters list them in).
pub const BUILT_IN_FLUIDS: [&str; 31] = [
    "Water",
    "Petrol",
    "RubbingAlcohol",
    "TaintedWater",
    "Beer",
    "Whiskey",
    "SodaPop",
    "Coffee",
    "Tea",
    "Wine",
    "Bleach",
    "Blood",
    "Honey",
    "Mead",
    "Acid",
    "SpiffoJuice",
    "SecretFlavoring",
    "CarbonatedWater",
    "CowMilk",
    "SheepMilk",
    "CleaningLiquid",
    "AnimalBlood",
    "AnimalGrease",
    "Dye",
    "HairDye",
    "Paint",
    "PoisonWeak",
    "PoisonNormal",
    "PoisonStrong",
    "PoisonPotent",
    "AnimalMilk",
];

/// E1: the built-in energy types.
pub const BUILT_IN_ENERGIES: [&str; 5] =
    ["Electric", "Mechanical", "Steam", "Thermal", "VoidEnergy"];

/// F5: the fluid categories in their fixed order.
pub const FLUID_CATEGORIES: [&str; 12] = [
    "Beverage",
    "Alcoholic",
    "Hazardous",
    "Medical",
    "Industrial",
    "Colors",
    "Dyes",
    "HairDyes",
    "Paint",
    "Fuel",
    "Poisons",
    "Water",
];

/// F6: the drinking effect properties, in the order the dump lists their getters' keys.
pub const FLUID_PROPERTY_KEYS: [&str; 14] = [
    "fatigueChange",
    "hungerChange",
    "stressChange",
    "thirstChange",
    "unhappyChange",
    "calories",
    "carbohydrates",
    "lipids",
    "proteins",
    "alcohol",
    "fluReduction",
    "painReduction",
    "enduranceChange",
    "foodSicknessChange",
];

/// F8: poison effects and their levels.
pub const POISON_EFFECTS: [(&str, u32); 6] = [
    ("None", 0),
    ("Mild", 1),
    ("Medium", 2),
    ("Severe", 3),
    ("Extreme", 4),
    ("Deadly", 100),
];

/// The built-in fluid of a block name, compared ignoring case (F2).
pub fn built_in_fluid(name: &str) -> Option<&'static str> {
    BUILT_IN_FLUIDS
        .iter()
        .copied()
        .find(|b| b.eq_ignore_ascii_case(name))
}

/// The built-in energy of a block name (E1).
pub fn built_in_energy(name: &str) -> Option<&'static str> {
    BUILT_IN_ENERGIES
        .iter()
        .copied()
        .find(|b| b.eq_ignore_ascii_case(name))
}

/// The position of a category name in the fixed order; names compare exactly (F5).
pub fn category_index(name: &str) -> Option<usize> {
    FLUID_CATEGORIES.iter().position(|c| *c == name)
}

/// The position of a poison effect name, compared exactly (F8).
pub fn poison_effect_index(name: &str) -> Option<usize> {
    POISON_EFFECTS
        .iter()
        .position(|(effect, _)| *effect == name)
}

/// An opaque colour: red, green and blue as 32-bit floats; alpha is always 1 (F4).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rgb(pub [f32; 3]);

/// The colour a fluid has without colour keys (F4).
pub const DEFAULT_FLUID_COLOUR: Rgb = Rgb([0.0, 0.0, 1.0]);

/// The measured colour table, from the spec file (F4).
const COLOUR_TABLE: &str = include_str!("../../../../spec/data/fluid-colors.tsv");
const COLOUR_TEXT_PREFIX: &str = "Color (";

/// The colour of a `ColorReference` name; `None` for a name the table does not have.
pub fn named_colour(name: &str) -> Option<Rgb> {
    static TABLE: OnceLock<HashMap<String, Rgb>> = OnceLock::new();
    TABLE.get_or_init(read_colour_table).get(name).copied()
}

fn read_colour_table() -> HashMap<String, Rgb> {
    COLOUR_TABLE
        .lines()
        .filter(|line| !line.starts_with('#'))
        .filter_map(|line| line.split_once('\t'))
        .filter_map(|(name, text)| Some((name.to_owned(), colour_of_text(text)?)))
        .collect()
}

/// `Color (r,g,b,a)` read back into its three channels.
fn colour_of_text(text: &str) -> Option<Rgb> {
    let inner = text.strip_prefix(COLOUR_TEXT_PREFIX)?.strip_suffix(')')?;
    let mut numbers = inner.split(',').map(|n| n.trim().parse::<f32>());
    let (r, g, b) = (
        numbers.next()?.ok()?,
        numbers.next()?.ok()?,
        numbers.next()?.ok()?,
    );
    Some(Rgb([r, g, b]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colour_table_reads_every_measured_name() {
        assert_eq!(read_colour_table().len(), 33);
        assert_eq!(named_colour("NoSuchColour"), None);
    }

    #[test]
    fn built_in_names_match_ignoring_case_and_categories_exactly() {
        assert_eq!(built_in_fluid("water"), Some("Water"));
        assert_eq!(built_in_fluid("ZzInvented"), None);
        assert_eq!(category_index("Water"), Some(11));
        assert_eq!(category_index("water"), None);
        assert_eq!(built_in_energy("thermal"), Some("Thermal"));
    }
}
