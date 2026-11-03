//! The text Lua shows when a fluid filter is printed (spec `spec/data/fluids.md`, "Values").

use super::{BUILT_IN_FLUIDS, BlendFilter, FLUID_CATEGORIES, built_in_fluid};

/// Taken from the golden, as the spec says.
const FILTER_TEXT_PREFIX: &str = "zombie.entity.components.fluids.FluidFilter@ADDR";
const EMPTY_FILTER_TEXT: &str = "{EMPTY_FILTER}";

impl BlendFilter {
    /// The filter text: its categories in category order, its built-in fluids in built-in order and how many
    /// fluid names it holds in all.
    pub fn display_text(&self) -> String {
        if self.categories.is_empty() && self.fluids.is_empty() {
            return format!("{FILTER_TEXT_PREFIX}{EMPTY_FILTER_TEXT}");
        }
        let mut built_in: Vec<&str> = self
            .fluids
            .iter()
            .filter_map(|f| built_in_fluid(f))
            .collect();
        built_in.sort_by_key(|f| BUILT_IN_FLUIDS.iter().position(|b| b == f));
        built_in.dedup();
        let categories: Vec<&str> = self
            .categories
            .iter()
            .map(|&i| FLUID_CATEGORIES[i])
            .collect();
        format!(
            "{FILTER_TEXT_PREFIX}{{<cats=[{}]><fluids=[{}]><strings={}>}}",
            categories.join(", "),
            built_in.join(", "),
            self.fluids.len()
        )
    }
}
