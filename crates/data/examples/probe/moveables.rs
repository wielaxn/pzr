//! Probe `moveable-weights`: the weight the moveable instance rule gives listed items (spec
//! item-derived-properties.md D22), next to their script weight. One JSON line per item.

use std::path::PathBuf;

use pz_data::items::find_item_key;
use pz_data::load_world;
use pz_data::script::script_sources;
use pz_data::tables::{ITEM_NAME_TABLE_PATH, TranslationTable};
use pz_data::tiles::{
    load_sprite_table, mod_tile_files, moveable_instance_weight, read_entity_sprites,
    stock_tile_files,
};

use crate::dump::{read_install_text, write_lines};
use crate::{json, options};

const DEFAULT_OUTPUT: &str = ".local/engine/moveable_weights.jsonl";
const MOD_VERSION_FOLDER: &str = "42";

pub fn run(args: &[String]) -> Result<(), String> {
    let options = options::parse(args, DEFAULT_OUTPUT, &["--items"])?;
    let wanted = options.extra.get("--items").ok_or("--items is required")?;
    let loaded =
        load_world(&script_sources(&options.install, &options.mods)).map_err(|e| e.to_string())?;
    let entities = read_entity_sprites(&script_sources(&options.install, &options.mods))
        .map_err(|e| e.to_string())?;
    let folders: Vec<PathBuf> = options
        .mod_folders()
        .iter()
        .map(|f| f.join(MOD_VERSION_FOLDER))
        .collect();
    let mods = mod_tile_files(&folders, &mut Vec::new());
    let sprites = load_sprite_table(&stock_tile_files(&options.install), &mods, &entities);
    let names =
        TranslationTable::from_json(&read_install_text(&options.install, ITEM_NAME_TABLE_PATH)?);
    let mut lines = Vec::new();
    for full_type in wanted.split(',') {
        let item = loaded
            .items
            .catalog
            .get(full_type)
            .ok_or(format!("no item {full_type}"))?;
        let own_name = names.display_name(full_type, item.display_name_key()) != full_type;
        let instance = moveable_instance_weight(item, own_name, &sprites);
        let script = find_item_key("weight").and_then(|id| item.property(id));
        lines.push(json::object(&[
            ("full".to_owned(), json::string(full_type)),
            (
                "script_weight".to_owned(),
                json::string(&format!("{script:?}")),
            ),
            (
                "instance_weight".to_owned(),
                instance.map_or("null".to_owned(), |w| f64::from(w).to_string()),
            ),
        ]));
    }
    write_lines(&options.output, lines.iter().map(String::as_str))?;
    lines.iter().for_each(|l| eprintln!("{l}"));
    Ok(())
}
