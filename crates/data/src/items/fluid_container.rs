//! The fluid container component as Lua sees it (spec item-derived-properties.md C5). The initial amount a new
//! instance gets (C5b) is drawn in `pz-items`.

use super::components::Component;
use super::values::read_number;

/// Smallest capacity a fluid container shows (C5).
const MIN_FLUID_CAPACITY: f32 = 0.05;
/// Fluid container defaults (C5).
const DEFAULT_FLUID_CAPACITY: f32 = 1.0;
const DEFAULT_CONTAINER_NAME: &str = "FluidContainer";
const DEFAULT_DRINK_SOUND: &str = "DrinkingFromGeneric";
const DEFAULT_RAIN_FACTOR: f32 = 0.0;
const DEFAULT_TRANSFER_RATE: f32 = 1.0;

/// The settings of a fluid container as Lua sees them (C5).
#[derive(Debug, Clone, PartialEq)]
pub struct FluidContainerSettings {
    pub capacity: f32,
    pub container_name: String,
    pub can_empty: bool,
    pub input_locked: bool,
    pub hidden_amount: bool,
    pub fills_with_clean_water: bool,
    pub initial_fluids_are_random: bool,
    pub rain_factor: f32,
    pub transfer_rate: f32,
    pub custom_drink_sound: String,
    pub initial_fluid_count: u32,
}

impl Component {
    /// C5: the fluid container's settings with their defaults.
    pub fn fluid_container_settings(&self) -> FluidContainerSettings {
        let number =
            |key: &str, default: f32| self.setting(key).and_then(read_number).unwrap_or(default);
        let flag = |key: &str, default: bool| {
            self.setting(key)
                .map_or(default, super::values::read_boolean)
        };
        let name = self
            .setting("ContainerName")
            .map(|n| n.chars().filter(|c| !c.is_whitespace()).collect());
        FluidContainerSettings {
            capacity: number("Capacity", DEFAULT_FLUID_CAPACITY).max(MIN_FLUID_CAPACITY),
            container_name: name.unwrap_or_else(|| DEFAULT_CONTAINER_NAME.to_owned()),
            can_empty: flag("Opened", true),
            input_locked: flag("InputLocked", false),
            hidden_amount: flag("HiddenAmount", false),
            fills_with_clean_water: flag("FillsWithCleanWater", false),
            initial_fluids_are_random: flag("PickRandomFluid", false),
            rain_factor: number("RainFactor", DEFAULT_RAIN_FACTOR),
            transfer_rate: number("TransferRate", DEFAULT_TRANSFER_RATE),
            custom_drink_sound: self
                .setting("CustomDrinkSound")
                .unwrap_or(DEFAULT_DRINK_SOUND)
                .to_owned(),
            initial_fluid_count: self.initial_fluids,
        }
    }
}
