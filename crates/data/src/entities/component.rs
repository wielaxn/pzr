//! The components of an entity script and how a `component <Type>` block is read into them (spec
//! entity-components.md N2, N3, C1 to C11).

use crate::items::{Component as ItemComponent, merge_component_block};
use crate::script::Block;

use super::component_type::{TYPES_WITHOUT_SCRIPT, is_component_type};
use super::crafting::{CraftBench, LogicComponent, LogicKind};
use super::menus::{ContextMenuConfig, WallCoveringConfig};
use super::overlays::{CraftBenchSounds, SpriteOverlayConfig};
use super::resources::Resources;
use super::sprite_config::SpriteConfig;
use super::ui_config::UiConfig;

/// One component of an entity.
#[derive(Debug, Clone, PartialEq)]
pub enum EntityComponent {
    UiConfig(UiConfig),
    SpriteConfig(Box<SpriteConfig>),
    CraftBench(CraftBench),
    Logic(LogicComponent),
    ContextMenuConfig(ContextMenuConfig),
    WallCoveringConfig(WallCoveringConfig),
    Resources(Resources),
    SpriteOverlayConfig(SpriteOverlayConfig),
    CraftBenchSounds(CraftBenchSounds),
    /// The fluid container, read with the item rules (item-derived-properties C5), and the initial fluids it lists.
    FluidContainer(Box<FluidContainerComponent>),
    /// The recipe of the entity is read by the recipe reader (craft-recipes N1).
    CraftRecipe,
    /// A type that reads nothing (`Attributes`, `Lua`, `Parts`, `Signals`, `TestComponent`, `Durability`).
    Plain(&'static str),
}

/// A fluid container component of an entity.
#[derive(Debug, Clone, PartialEq)]
pub struct FluidContainerComponent {
    pub component: Option<ItemComponent>,
    /// `Fluids { fluid = <Name>:<fraction> }` entries, in order; later blocks append.
    pub initial_fluids: Vec<(String, f32)>,
}

/// What a `component <Type>` block did.
pub enum BlockOutcome {
    /// The block was read into the entity's component of that type.
    Read,
    /// The block names no component type (or `Undefined`): it is ignored and the entity still loads (N2).
    Ignored,
}

impl EntityComponent {
    /// The type name Lua's `ComponentType` has for this component.
    pub fn type_name(&self) -> &'static str {
        match self {
            EntityComponent::UiConfig(_) => "UiConfig",
            EntityComponent::SpriteConfig(_) => "SpriteConfig",
            EntityComponent::CraftBench(_) => "CraftBench",
            EntityComponent::Logic(l) => logic_name(l.kind),
            EntityComponent::ContextMenuConfig(_) => "ContextMenuConfig",
            EntityComponent::WallCoveringConfig(_) => "WallCoveringConfig",
            EntityComponent::Resources(_) => "Resources",
            EntityComponent::SpriteOverlayConfig(_) => "SpriteOverlayConfig",
            EntityComponent::CraftBenchSounds(_) => "CraftBenchSounds",
            EntityComponent::FluidContainer(_) => "FluidContainer",
            EntityComponent::CraftRecipe => "CraftRecipe",
            EntityComponent::Plain(name) => name,
        }
    }

    /// A new component of the named type, with nothing read yet. None for `Undefined` and for names that are
    /// no component type.
    fn new_of_type(name: &str) -> Option<EntityComponent> {
        if let Some(kind) = LogicKind::from_name(name) {
            return Some(EntityComponent::Logic(LogicComponent::new(kind)));
        }
        Some(match name {
            "UiConfig" => EntityComponent::UiConfig(UiConfig::default()),
            "SpriteConfig" => EntityComponent::SpriteConfig(Box::default()),
            "CraftBench" => EntityComponent::CraftBench(CraftBench::default()),
            "ContextMenuConfig" => EntityComponent::ContextMenuConfig(ContextMenuConfig::default()),
            "WallCoveringConfig" => {
                EntityComponent::WallCoveringConfig(WallCoveringConfig::default())
            }
            "Resources" => EntityComponent::Resources(Resources::default()),
            "SpriteOverlayConfig" => {
                EntityComponent::SpriteOverlayConfig(SpriteOverlayConfig::default())
            }
            "CraftBenchSounds" => EntityComponent::CraftBenchSounds(CraftBenchSounds::default()),
            "FluidContainer" => {
                EntityComponent::FluidContainer(Box::new(FluidContainerComponent {
                    component: None,
                    initial_fluids: Vec::new(),
                }))
            }
            "CraftRecipe" => EntityComponent::CraftRecipe,
            "Attributes" => EntityComponent::Plain("Attributes"),
            "Lua" => EntityComponent::Plain("Lua"),
            "Parts" => EntityComponent::Plain("Parts"),
            "Signals" => EntityComponent::Plain("Signals"),
            "TestComponent" => EntityComponent::Plain("TestComponent"),
            "Durability" => EntityComponent::Plain("Durability"),
            _ => return None,
        })
    }

    /// Reads one block onto this component. An error removes the entity.
    fn apply_block(&mut self, block: &Block<'_>) -> Result<(), String> {
        match self {
            EntityComponent::UiConfig(c) => c.apply_block(block),
            EntityComponent::SpriteConfig(c) => c.apply_block(block)?,
            EntityComponent::CraftBench(c) => c.apply_block(block)?,
            EntityComponent::Logic(c) => c.apply_block(block)?,
            EntityComponent::ContextMenuConfig(c) => c.apply_block(block)?,
            EntityComponent::WallCoveringConfig(c) => c.apply_block(block)?,
            EntityComponent::Resources(c) => c.apply_block(block)?,
            EntityComponent::SpriteOverlayConfig(c) => c.apply_block(block)?,
            EntityComponent::CraftBenchSounds(c) => c.apply_block(block),
            EntityComponent::FluidContainer(c) => c.apply_block(block)?,
            EntityComponent::CraftRecipe | EntityComponent::Plain(_) => {}
        }
        Ok(())
    }
}

fn logic_name(kind: LogicKind) -> &'static str {
    match kind {
        LogicKind::CraftLogic => "CraftLogic",
        LogicKind::DryingCraftLogic => "DryingCraftLogic",
        LogicKind::FurnaceLogic => "FurnaceLogic",
        LogicKind::DryingLogic => "DryingLogic",
        LogicKind::MashingLogic => "MashingLogic",
    }
}

impl FluidContainerComponent {
    fn apply_block(&mut self, block: &Block<'_>) -> Result<(), String> {
        let mut items = self.component.take().into_iter().collect::<Vec<_>>();
        merge_component_block(&mut items, block)
            .map_err(|bad| format!("{} = {} is not a number", bad.key, bad.value))?;
        self.component = items.into_iter().next();
        for fluids in block.children().filter(|c| c.kind() == "Fluids") {
            for entry in fluids.entries() {
                if let Some(fluid) = initial_fluid(entry) {
                    self.initial_fluids.push(fluid);
                }
            }
        }
        Ok(())
    }
}

/// `fluid = <Name>:<fraction>`: the fluid name and the fraction of the capacity it fills.
fn initial_fluid(entry: &str) -> Option<(String, f32)> {
    let (key, value) = entry.split_once('=')?;
    if !key.trim().eq_ignore_ascii_case("fluid") {
        return None;
    }
    let (name, fraction) = value.trim().split_once(':')?;
    let fraction = crate::items::read_number(fraction.trim()).unwrap_or(0.0);
    Some((name.trim().to_owned(), fraction))
}

/// A list of components in the order of first appearance (N3).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ComponentList {
    pub components: Vec<EntityComponent>,
}

impl ComponentList {
    /// N2, N3: a `component <Type>` block is read into the entity's component of that type, created at the end of
    /// the list the first time. A name that is not a type, or `Undefined`, is ignored; `Script` and `MetaTag`
    /// fail the entity.
    pub fn read_component_block(&mut self, block: &Block<'_>) -> Result<BlockOutcome, String> {
        let type_name = block.name();
        if TYPES_WITHOUT_SCRIPT.contains(&type_name) {
            return Err(format!("component type {type_name} has no script class"));
        }
        if !is_component_type(type_name) {
            return Ok(BlockOutcome::Ignored);
        }
        let Some(fresh) = EntityComponent::new_of_type(type_name) else {
            return Ok(BlockOutcome::Ignored);
        };
        let at = self.position_of(type_name).unwrap_or_else(|| {
            self.components.push(fresh);
            self.components.len() - 1
        });
        self.components[at].apply_block(block)?;
        Ok(BlockOutcome::Read)
    }

    /// N4: a template's component of this type: created, nothing copied (a sprite overlay config keeps its styles).
    pub fn create_from_template(
        &mut self,
        template_component: &EntityComponent,
    ) -> Result<(), String> {
        if matches!(template_component, EntityComponent::SpriteConfig(_)) {
            return Err("a template cannot hold a SpriteConfig".to_owned());
        }
        let type_name = template_component.type_name();
        if self.position_of(type_name).is_some() {
            return Ok(());
        }
        let created = match template_component {
            EntityComponent::SpriteOverlayConfig(_) => template_component.clone(),
            other => {
                EntityComponent::new_of_type(other.type_name()).unwrap_or_else(|| other.clone())
            }
        };
        self.components.push(created);
        Ok(())
    }

    fn position_of(&self, type_name: &str) -> Option<usize> {
        self.components
            .iter()
            .position(|c| c.type_name() == type_name)
    }

    pub fn get(&self, type_name: &str) -> Option<&EntityComponent> {
        self.components.iter().find(|c| c.type_name() == type_name)
    }
}
