//! Fluid and energy definition scripts (spec `spec/data/fluids.md`): `fluid` and `energy` blocks merged into
//! definitions, listed in hash order of their names.
//!
//! [`FluidReader::read_module`] takes the module blocks of every script file in load order;
//! [`FluidReader::finish`] gives the [`FluidCatalog`]. Display names need the install's translation tables
//! ([`crate::tables`]).

mod energy;
mod filter_text;
mod fluid;
mod names;

pub use energy::EnergyDefinition;
pub(crate) use fluid::add_block_to_filter;
pub use fluid::{BlendFilter, FluidDefinition};
pub use names::{
    BUILT_IN_FLUIDS, FLUID_CATEGORIES, FLUID_PROPERTY_KEYS, POISON_EFFECTS, Rgb, built_in_fluid,
    category_index,
};

use std::collections::{HashMap, HashSet};

use crate::hashing::in_hash_order;
use crate::script::{Block, DefinitionOrigin, LoadProblem};

const FLUID_KIND: &str = "fluid";
const ENERGY_KIND: &str = "energy";

/// The fluid and energy definitions, each list in hash order of names (F11).
#[derive(Debug, Clone, Default)]
pub struct FluidCatalog {
    pub fluids: Vec<FluidDefinition>,
    pub energies: Vec<EnergyDefinition>,
    pub problems: Vec<LoadProblem>,
}

impl FluidCatalog {
    /// The fluid of a name (fluids are looked up by name without module; Ranges and edge cases).
    pub fn fluid(&self, name: &str) -> Option<&FluidDefinition> {
        self.fluids.iter().find(|f| f.identity.name == name)
    }

    /// The energy of a name.
    pub fn energy(&self, name: &str) -> Option<&EnergyDefinition> {
        self.energies.iter().find(|e| e.identity.name == name)
    }
}

/// Collects fluid and energy definitions in load order.
#[derive(Debug, Default)]
pub struct FluidReader {
    fluids: Vec<FluidDefinition>,
    fluid_slots: HashMap<String, usize>,
    removed: HashSet<String>,
    energies: Vec<EnergyDefinition>,
    energy_slots: HashMap<String, usize>,
    problems: Vec<LoadProblem>,
}

impl FluidReader {
    /// Reads the `fluid` and `energy` blocks of one module block.
    pub fn read_module(&mut self, module: &Block<'_>, origin: DefinitionOrigin<'_>) {
        for block in module.children() {
            match block.kind() {
                FLUID_KIND => self.read_fluid(module.name(), block, origin),
                ENERGY_KIND => self.read_energy(module.name(), block, origin),
                _ => {}
            }
        }
    }

    /// F10: repeated definitions (same module and name) apply onto one fluid; a reading error removes it.
    fn read_fluid(&mut self, module: &str, block: &Block<'_>, origin: DefinitionOrigin<'_>) {
        let full_name = format!("{module}.{}", block.name());
        if self.removed.contains(&full_name) {
            return;
        }
        let slot = *self
            .fluid_slots
            .entry(full_name.clone())
            .or_insert_with(|| {
                self.fluids.push(FluidDefinition::new(module, block.name()));
                self.fluids.len() - 1
            });
        if let Err(rejection) = self.fluids[slot].apply_block(block, origin) {
            self.problems.push(LoadProblem::ScriptRemoved {
                kind: FLUID_KIND,
                full_name: full_name.clone(),
                file_name: origin.file_name.to_owned(),
                reason: rejection.0,
            });
            self.removed.insert(full_name);
        }
    }

    fn read_energy(&mut self, module: &str, block: &Block<'_>, origin: DefinitionOrigin<'_>) {
        let full_name = format!("{module}.{}", block.name());
        let slot = *self.energy_slots.entry(full_name).or_insert_with(|| {
            self.energies
                .push(EnergyDefinition::new(module, block.name()));
            self.energies.len() - 1
        });
        self.energies[slot].apply_block(block, origin);
    }

    /// F11: the loaded definitions in hash order of their names.
    pub fn finish(self) -> FluidCatalog {
        let fluids: Vec<FluidDefinition> = self
            .fluids
            .into_iter()
            .filter(|f| !self.removed.contains(&f.identity.full_name()))
            .collect();
        FluidCatalog {
            fluids: in_name_hash_order(fluids, |f| &f.identity.name),
            energies: in_name_hash_order(self.energies, |e| &e.identity.name),
            problems: self.problems,
        }
    }
}

fn in_name_hash_order<T>(list: Vec<T>, name: impl Fn(&T) -> &String) -> Vec<T> {
    let names: Vec<&String> = list.iter().map(&name).collect();
    let order = in_hash_order(&names);
    let mut slots: Vec<Option<T>> = list.into_iter().map(Some).collect();
    order.into_iter().filter_map(|i| slots[i].take()).collect()
}

#[cfg(test)]
mod tests;
