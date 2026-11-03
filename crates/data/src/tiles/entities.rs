//! The sprites entity scripts name in their `SpriteConfig` rows (spec tile-definitions.md E1, V3).

use crate::DataError;
use crate::script::{Block, ScriptSource, read_all_script_files, split_at_first_equals};

use super::load::EntitySprites;

const ENTITY_KIND: &str = "entity";
const COMPONENT_KIND: &str = "component";
const SPRITE_CONFIG: &str = "SpriteConfig";
const ROW_KEY: &str = "row";
/// Words of a row that mark empty cells.
const EMPTY_CELL_WORDS: [&str; 2] = ["true", "false"];

/// Every entity script in first-met order (later definitions replace the sprite list), with the sprites its
/// `SpriteConfig` rows name.
pub fn read_entity_sprites(sources: &[ScriptSource]) -> Result<Vec<EntitySprites>, DataError> {
    let mut entities: Vec<EntitySprites> = Vec::new();
    read_all_script_files(sources, |module, _| {
        for entity in entities_of_module(module) {
            match entities.iter_mut().find(|e| e.entity == entity.entity) {
                Some(existing) => *existing = entity,
                None => entities.push(entity),
            }
        }
    })?;
    Ok(entities)
}

/// The entities of one module block.
pub fn entities_of_module(module: &Block<'_>) -> Vec<EntitySprites> {
    module
        .children()
        .filter(|b| b.kind() == ENTITY_KIND)
        .map(|entity| EntitySprites {
            entity: entity.name().to_owned(),
            sprites: sprite_config_rows(entity),
        })
        .collect()
}

fn sprite_config_rows(entity: &Block<'_>) -> Vec<String> {
    let mut names = Vec::new();
    let configs = entity
        .children()
        .filter(|c| c.kind() == COMPONENT_KIND && c.name() == SPRITE_CONFIG);
    for config in configs {
        collect_rows(config, &mut names);
    }
    names
}

/// Rows at any depth below the component (faces, layers).
fn collect_rows(block: &Block<'_>, names: &mut Vec<String>) {
    for (key, value) in block.entries().filter_map(split_at_first_equals) {
        if key.eq_ignore_ascii_case(ROW_KEY) {
            names.extend(
                value
                    .split_whitespace()
                    .filter(|w| !EMPTY_CELL_WORDS.contains(w))
                    .map(str::to_owned),
            );
        }
    }
    for child in block.children() {
        collect_rows(child, names);
    }
}
