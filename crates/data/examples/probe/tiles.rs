//! Probe `tiles`: the engine's sprite name table for harness `data_tiles` (format:
//! `tools/parity/data_tiles/README.md`; values: spec `spec/data/tile-definitions.md` G1 to G6).

use std::path::PathBuf;

use pz_data::script::script_sources;
use pz_data::tiles::view::{
    facing, fascia_edge, item_height, moves_with_wind, sheet_grid_id, should_have_collision,
    sloped_surface_direction, sloped_surface_height, stack_replace_tile_offset, surface,
};
use pz_data::tiles::{
    FLAG_TYPES, OBJECT_TYPES, Sprite, load_sprite_table, mod_tile_files, read_entity_sprites,
    stock_tile_files,
};

use crate::dump::{flag, number, object_text, text, write_lines};
use crate::{json, options};

/// Where the dump goes unless `--out` is given (harness `scenario.toml`, `[engine] output`).
const DEFAULT_OUTPUT: &str = ".local/engine/tiles_dump.jsonl";
/// The version folder of a mod that holds its `mod.info` and `media` (item-scripts Files and order 5).
const MOD_VERSION_FOLDER: &str = "42";
/// Object type name meaning none (G1).
const NO_TYPE: &str = "MAX";

pub fn run(args: &[String]) -> Result<(), String> {
    let options = options::parse(args, DEFAULT_OUTPUT, &[])?;
    let entities = read_entity_sprites(&script_sources(&options.install, &options.mods))
        .map_err(|e| e.to_string())?;
    let mut problems = Vec::new();
    let folders: Vec<PathBuf> = options
        .mod_folders()
        .iter()
        .map(|f| f.join(MOD_VERSION_FOLDER))
        .collect();
    let mods = mod_tile_files(&folders, &mut problems);
    let table = load_sprite_table(&stock_tile_files(&options.install), &mods, &entities);
    for problem in problems.iter().chain(&table.problems) {
        eprintln!("tile problem: {problem}");
    }
    let mut names: Vec<&String> = table.sprites.keys().collect();
    names.sort();
    let lines: Vec<String> = names
        .iter()
        .map(|n| sprite_line(n, &table.sprites[*n]))
        .collect();
    write_lines(&options.output, lines.iter().map(String::as_str))?;
    eprintln!(
        "probe tiles: {} sprites written to {}",
        lines.len(),
        options.output.display()
    );
    Ok(())
}

fn sprite_line(key: &str, sprite: &Sprite) -> String {
    let props: Vec<String> = sprite
        .properties
        .iter()
        .map(|(k, v)| json::array(&[json::string(k), json::string(v)]))
        .collect();
    let flags: Vec<String> = sprite
        .flags
        .iter()
        .map(|&i| json::string(FLAG_TYPES[i]))
        .collect();
    let mut fields = vec![
        ("kind".to_owned(), json::string("sprite")),
        ("name".to_owned(), json::string(key)),
        ("id".to_owned(), sprite.id.to_string()),
        ("values".to_owned(), json::object(&values(sprite))),
        ("props".to_owned(), json::array(&props)),
        ("flags".to_owned(), json::array(&flags)),
    ];
    if let Some(grid) = &sprite.grid {
        let numbers = [
            ("w", grid.width),
            ("h", grid.height),
            ("levels", grid.levels),
            ("x", grid.x),
            ("y", grid.y),
            ("z", grid.z),
            ("index", grid.index),
            ("count", grid.count),
        ];
        let mut grid_fields: Vec<(String, String)> = numbers
            .iter()
            .map(|(k, v)| ((*k).to_owned(), v.to_string()))
            .collect();
        grid_fields.push(("anchor".to_owned(), json::string(&grid.anchor)));
        fields.push(("grid".to_owned(), json::object(&grid_fields)));
    }
    json::object(&fields)
}

/// G1 to G6.
fn values(sprite: &Sprite) -> Vec<(String, String)> {
    let kind = sprite.object_type.map_or(NO_TYPE, |i| OBJECT_TYPES[i]);
    let int = |v: i32| number(f64::from(v));
    let mut values = vec![
        ("getID", int(sprite.id)),
        ("getTileType", object_text(kind)),
        ("getType", object_text(kind)),
        ("isMoveWithWind", flag(moves_with_wind(sprite))),
        ("shouldHaveCollision", flag(should_have_collision(sprite))),
        ("isWallSE", flag(sprite.has_flag("WallSE"))),
        ("getSurface", int(surface(sprite))),
        ("getItemHeight", int(item_height(sprite))),
        ("isTable", flag(sprite.property("IsTable").is_some())),
        ("isTableTop", flag(sprite.property("IsTableTop").is_some())),
        (
            "isSurfaceOffset",
            flag(sprite.property("IsSurfaceOffset").is_some()),
        ),
        (
            "getStackReplaceTileOffset",
            int(stack_replace_tile_offset(sprite)),
        ),
        ("hasNoTextures", flag(true)),
        ("getFrameCount", int(1)),
        ("hasAnimation", flag(false)),
        (
            "props:getSlopedSurfaceHeightMin",
            int(sloped_surface_height(sprite, "SlopedSurfaceHeightMin")),
        ),
        (
            "props:getSlopedSurfaceHeightMax",
            int(sloped_surface_height(sprite, "SlopedSurfaceHeightMax")),
        ),
    ];
    let sheet_name = sprite.name.as_deref().unwrap_or(MISSING_NAME_FOR_SHEET);
    values.push((
        "getSheetGridIdFromName",
        sheet_grid_id(sheet_name).map_or_else(|e| text_error(&e), int),
    ));
    if let Some(name) = &sprite.name {
        values.push(("getName", text(name)));
    }
    let optional = [
        (
            "getParentObjectName",
            sprite.parent_name.as_deref().map(text),
        ),
        ("getFacing", facing(sprite).map(object_text)),
        ("getFasciaEdge", fascia_edge(sprite).map(object_text)),
        (
            "getSlopedSurfaceDirection",
            sloped_surface_direction(sprite).map(object_text),
        ),
    ];
    values.extend(optional.into_iter().filter_map(|(k, v)| v.map(|v| (k, v))));
    values.into_iter().map(|(k, v)| (k.to_owned(), v)).collect()
}

/// G5: a sprite without a name of its own (L4, L5) reads its sheet id from no name: -1.
const MISSING_NAME_FOR_SHEET: &str = "";

fn text_error(message: &str) -> String {
    json::string(&format!("e:{message}"))
}
