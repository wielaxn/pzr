//! Probe `items`: the engine's item dump for harness `data_items` (format: `tools/parity/data_items/README.md`).
//!
//! Each line is `{"kind":"item","full":...,"props":{getter: encoded value}}`. Values come from `pz_data::items`;
//! this probe only names them with their Lua getters and encodes them. Properties the engine does not produce
//! (the harness's deferred list) are left out, so the harness can tell them from wrong values.

mod components;
mod getters;
mod inputs;
mod props;

use std::path::PathBuf;

use pz_data::items::{ItemScript, RecipeValues};
use pz_data::load_world;
use pz_data::script::script_sources;

use crate::{dump, json, options};
use inputs::{ItemInputs, read_inputs};

/// Where the dump goes unless `--out` is given (harness `scenario.toml`, `[engine] output`).
const DEFAULT_OUTPUT: &str = ".local/engine/items_dump.jsonl";
/// The flags that give the world's discomfort factor (one is required; item-derived-properties.md D15).
const SANDBOX_VARS_FLAG: &str = "--sandbox-vars";
const DISCOMFORT_FACTOR_FLAG: &str = "--discomfort-factor";

pub fn run(args: &[String]) -> Result<(), String> {
    let options = options::parse(
        args,
        DEFAULT_OUTPUT,
        &[SANDBOX_VARS_FLAG, DISCOMFORT_FACTOR_FLAG],
    )?;
    let inputs = read_inputs(
        &options.install,
        options.extra.get(SANDBOX_VARS_FLAG).map(PathBuf::from),
        options
            .extra
            .get(DISCOMFORT_FACTOR_FLAG)
            .map(String::as_str),
    )?;
    eprintln!(
        "probe items: discomfort factor {} ({})",
        inputs.discomfort_factor, inputs.discomfort_source
    );
    let mut loaded =
        load_world(&script_sources(&options.install, &options.mods)).map_err(|e| e.to_string())?;
    for problem in &loaded.items.problems {
        eprintln!("load problem: {problem:?}");
    }
    // U6: the dump reads the items in ascending full type order, so the linked values are read in that order.
    let mut order: Vec<String> = loaded
        .items
        .catalog
        .all()
        .iter()
        .map(ItemScript::full_type)
        .collect();
    order.sort();
    loaded.read_recipe_values_in_order(&order);
    let lines: Vec<(String, String)> = order
        .iter()
        .filter_map(|full| loaded.items.catalog.get(full))
        .map(|item| (item.full_type(), item_line(item, &inputs)))
        .collect();
    dump::write_lines(&options.output, lines.iter().map(|(_, line)| line.as_str()))?;
    eprintln!(
        "probe items: {} items written to {}",
        lines.len(),
        options.output.display()
    );
    Ok(())
}

/// The six recipe values of an item (craft-recipes.md U1 to U7), as the dumps encode them.
pub fn recipe_value_props(values: &RecipeValues) -> Vec<(String, String)> {
    dump::recipe_value_props(
        &values.researchable,
        &values.used_in,
        values.product,
        values.used_in_build,
    )
}

fn item_line(item: &ItemScript, inputs: &ItemInputs) -> String {
    let fields = [
        ("kind".to_owned(), json::string("item")),
        ("full".to_owned(), json::string(&item.full_type())),
        (
            "props".to_owned(),
            json::object(&props::item_props(item, inputs)),
        ),
    ];
    json::object(&fields)
}
