//! Entity scripts and their components (spec `spec/data/entity-components.md`): benches, furniture and other
//! objects the player builds or uses, each a name and a set of components.
//!
//! [`EntityReader`] is fed module by module; [`EntityReader::finish`] numbers the entities after the items and
//! gives the [`EntityCatalog`]. Errors that stop the world are not raised while reading (N6): ask the catalog
//! ([`EntityCatalog::script_errors`] after reading, [`EntityCatalog::sprite_errors`] once the tile table is known).
//! What the `UiConfig` component names is resolved through the skins ([`crate::xui_skins`]).

mod component;
mod component_type;
mod crafting;
mod menus;
mod names;
mod overlays;
mod resources;
mod sprite_config;
mod tag_query;
#[cfg(test)]
mod tests;
mod ui_config;

pub use component::{ComponentList, EntityComponent, FluidContainerComponent};
pub use component_type::{COMPONENT_TYPES, is_component_type};
pub use crafting::{CraftBench, LogicComponent, LogicKind, RESOURCE_CHANNELS, StartMode};
pub use menus::{ContextEntry, ContextMenuConfig, WallCoveringConfig};
pub use names::{NO_UI_DISPLAY_NAME, display_name_debug, entity_recipe_name, entity_style_of};
pub use overlays::{BenchSound, CraftBenchSounds, OverlayStyle, SpriteOverlayConfig};
pub use resources::{ResourceGroup, Resources};
pub use sprite_config::{FACE_COUNT, Face, SpriteConfig, Tile};
pub use tag_query::TagQuery;
pub use ui_config::UiConfig;

use std::collections::HashMap;

use crate::hashing::registry_ids;
use crate::recipes::WorldStartError;
use crate::script::{
    Block, DefinitionOrigin, Identity, LoadProblem, ScriptObject, ScriptRegistry, ScriptSwitches,
    name_without_kind_word, nested_entries, read_generic_block,
};

const ENTITY_KIND: &str = "entity";
const TEMPLATE_KIND: &str = "template";
const COMPONENT_BLOCK: &str = "component";
const TEMPLATE_KEY: &str = "entityTemplate";

/// The module-level `template entity <Name>` blocks start with this word in their name.
const ENTITY_TEMPLATE_PREFIX: &str = "entity ";

/// An entity as its definitions describe it.
#[derive(Debug, Clone)]
pub struct EntityScript {
    pub identity: Identity,
    pub switches: ScriptSwitches,
    pub components: ComponentList,
    /// R2: the id after the items' ids.
    pub registry_id: u32,
}

impl ScriptObject for EntityScript {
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

impl EntityScript {
    fn new(module: &str, name: &str) -> EntityScript {
        EntityScript {
            identity: Identity::new(module, name),
            switches: ScriptSwitches::default(),
            components: ComponentList::default(),
            registry_id: 0,
        }
    }

    /// `getComponentScriptFor(ComponentType.X)`.
    pub fn component(&self, type_name: &str) -> Option<&EntityComponent> {
        self.components.get(type_name)
    }

    pub fn ui_config(&self) -> Option<&UiConfig> {
        match self.component("UiConfig") {
            Some(EntityComponent::UiConfig(config)) => Some(config),
            _ => None,
        }
    }

    pub fn sprite_config(&self) -> Option<&SpriteConfig> {
        match self.component("SpriteConfig") {
            Some(EntityComponent::SpriteConfig(config)) => Some(config),
            _ => None,
        }
    }

    pub fn craft_bench(&self) -> Option<&CraftBench> {
        match self.component("CraftBench") {
            Some(EntityComponent::CraftBench(bench)) => Some(bench),
            _ => None,
        }
    }

    /// C5, C6: the craft recipes the bench offers, in the list order of `recipes`.
    pub fn bench_recipes<'r>(
        &self,
        recipes: &'r [crate::recipes::CraftRecipe],
    ) -> Vec<&'r crate::recipes::CraftRecipe> {
        match self.craft_bench().and_then(|b| b.recipes.as_ref()) {
            Some(query) => query.matching(recipes),
            None => Vec::new(),
        }
    }

    /// N6: errors this entity raises once all scripts are read: a bench with no recipes, and resource lines that
    /// are not blueprints.
    fn script_errors(&self) -> Vec<WorldStartError> {
        let subject = self.identity.full_name();
        let mut errors = Vec::new();
        if self.craft_bench().is_some_and(|b| b.recipes.is_none()) {
            errors.push(WorldStartError {
                subject: subject.clone(),
                reason: "Recipe tag query null or whitespace".to_owned(),
            });
        }
        if let Some(EntityComponent::Resources(resources)) = self.component("Resources")
            && let Err(reason) = resources.check_lines()
        {
            errors.push(WorldStartError { subject, reason });
        }
        errors
    }
}

/// The entities that loaded, in the game's list order.
#[derive(Debug, Clone, Default)]
pub struct EntityCatalog {
    pub entities: Vec<EntityScript>,
    pub problems: Vec<LoadProblem>,
}

impl EntityCatalog {
    /// `getGameEntityScript(name)`.
    pub fn get(&self, name: &str) -> Option<&EntityScript> {
        self.entities.iter().find(|e| e.identity.name == name)
    }

    /// N6: errors raised after the scripts are read.
    pub fn script_errors(&self) -> Vec<WorldStartError> {
        self.entities
            .iter()
            .flat_map(EntityScript::script_errors)
            .collect()
    }

    /// N6, C3: errors raised when the sprite configs are processed after the tile definitions: a config that is
    /// not valid, a sprite that is not in the tile table, a sprite used by another entity or by another face.
    pub fn sprite_errors(&self, sprite_exists: &dyn Fn(&str) -> bool) -> Vec<WorldStartError> {
        let mut owners: HashMap<&str, &str> = HashMap::new();
        let mut errors = Vec::new();
        for entity in &self.entities {
            let Some(config) = entity.sprite_config() else {
                continue;
            };
            let subject = entity.identity.full_name();
            let mut fail = |reason: String| {
                errors.push(WorldStartError {
                    subject: subject.clone(),
                    reason,
                })
            };
            if !config.is_valid() {
                fail("sprite config is not valid".to_owned());
            }
            for name in &config.tile_names {
                if !sprite_exists(name) {
                    fail(format!("sprite {name} does not exist"));
                } else if let Some(other) = owners.insert(name, &entity.identity.name)
                    && other != entity.identity.name
                {
                    fail(format!("sprite {name} is already used by {other}"));
                }
            }
        }
        errors
    }
}

/// Reads `entity` and `template entity` blocks.
pub struct EntityReader {
    entities: ScriptRegistry<EntityScript>,
    templates: HashMap<String, ComponentList>,
    /// Every full type met, in order, for the registry ids (removed and disabled ones count).
    seen: Vec<String>,
}

impl Default for EntityReader {
    fn default() -> Self {
        EntityReader {
            entities: ScriptRegistry::new(ENTITY_KIND),
            templates: HashMap::new(),
            seen: Vec::new(),
        }
    }
}

impl EntityReader {
    pub fn read_module(&mut self, module: &Block<'_>, origin: DefinitionOrigin<'_>) {
        let module_name = module.name();
        self.entities.note_module(module_name);
        for block in module.children() {
            match block.kind() {
                ENTITY_KIND => self.read_entity(module_name, block, origin),
                TEMPLATE_KIND => self.read_template(block),
                _ => {}
            }
        }
    }

    /// N4: `template entity <Name> { component ... }`. Templates must come before the entities that name them.
    fn read_template(&mut self, block: &Block<'_>) {
        let Some(name) = block.name().strip_prefix(ENTITY_TEMPLATE_PREFIX) else {
            return;
        };
        let Some(reread) = read_generic_block(block.text) else {
            return;
        };
        let mut list = ComponentList::default();
        for child in reread
            .children()
            .filter(|c| c.kind().eq_ignore_ascii_case(COMPONENT_BLOCK))
        {
            // A template that fails to read keeps what it read; the entities that use it fail on their own.
            let _ = list.read_component_block(child);
        }
        self.templates.insert(name.trim().to_owned(), list);
    }

    fn read_entity(&mut self, module: &str, block: &Block<'_>, origin: DefinitionOrigin<'_>) {
        let name = name_without_kind_word(block.header, ENTITY_KIND);
        let full_type = format!("{module}.{name}");
        if !self.seen.contains(&full_type) {
            self.seen.push(full_type);
        }
        let templates = &self.templates;
        self.entities.define(
            (module, &name),
            block.text,
            origin,
            || EntityScript::new(module, &name),
            |script| match read_generic_block(block.text) {
                Some(reread) => apply_definition(script, &reread, templates),
                None => Err("the definition holds no block".to_owned()),
            },
        );
    }

    /// R2: the entities are numbered after the `item_ids` ids of the items, in the hash order of all full types
    /// met.
    pub fn finish(self, item_ids: u32) -> EntityCatalog {
        let (mut entities, problems) = self.entities.finish();
        let seen: Vec<&str> = self.seen.iter().map(String::as_str).collect();
        let ids = registry_ids(&seen);
        for entity in &mut entities {
            let full_type = entity.identity.full_name();
            if let Some(at) = self.seen.iter().position(|s| *s == full_type) {
                entity.registry_id = item_ids + ids[at];
            }
        }
        EntityCatalog { entities, problems }
    }
}

/// N1, N3, N4: one definition of an entity. An error removes the entity.
fn apply_definition(
    script: &mut EntityScript,
    block: &Block<'_>,
    templates: &HashMap<String, ComponentList>,
) -> Result<(), String> {
    let mut template_name = None;
    for (key, value) in nested_entries(block).filter(|(_, value)| !value.is_empty()) {
        if script.switches.apply(key, value) {
            continue;
        }
        if key.eq_ignore_ascii_case(TEMPLATE_KEY) {
            template_name = Some(value);
        }
    }
    if let Some(name) = template_name {
        let template = templates
            .get(name)
            .ok_or_else(|| format!("entity template {name} not found"))?;
        for component in &template.components {
            script.components.create_from_template(component)?;
        }
    }
    for child in block
        .children()
        .filter(|c| c.kind().eq_ignore_ascii_case(COMPONENT_BLOCK))
    {
        script.components.read_component_block(child)?;
    }
    Ok(())
}
