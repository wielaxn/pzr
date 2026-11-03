//! The component type names an entity script's `component` blocks may use (spec entity-components.md N2, C1).

/// C1: the 23 component types and `Undefined`, compared exactly.
pub const COMPONENT_TYPES: [&str; 24] = [
    "Attributes",
    "FluidContainer",
    "SpriteConfig",
    "Lua",
    "Parts",
    "Signals",
    "Script",
    "UiConfig",
    "CraftLogic",
    "FurnaceLogic",
    "TestComponent",
    "MashingLogic",
    "DryingLogic",
    "MetaTag",
    "Resources",
    "CraftBench",
    "CraftRecipe",
    "Durability",
    "DryingCraftLogic",
    "ContextMenuConfig",
    "SpriteOverlayConfig",
    "CraftBenchSounds",
    "WallCoveringConfig",
    "Undefined",
];

/// N2: component types that are named but have no script class: an entity naming one fails to load.
pub const TYPES_WITHOUT_SCRIPT: [&str; 2] = ["Script", "MetaTag"];

/// True when `name` is a component type (exact case).
pub fn is_component_type(name: &str) -> bool {
    COMPONENT_TYPES.contains(&name)
}
