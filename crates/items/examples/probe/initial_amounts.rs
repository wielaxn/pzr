//! Probe `initial-amounts`: draws of the initial fluid amount of fluid container items, for a statistical
//! comparison with the oracle (spec item-derived-properties.md C5b; statistical tier).
//!
//! `probe initial-amounts --items Base.A,Base.B [--draws N] [--seed S]` writes one JSON line per item with its
//! draw range and `N` draws from the world generator seeded with `S`.

use pz_core::WorldRng;
use pz_data::items::ComponentKind;
use pz_data::load_world;
use pz_data::script::script_sources;
use pz_items::fluid_spawn::initial_amount_range;

use crate::dump::write_lines;
use crate::{json, options};

const DEFAULT_OUTPUT: &str = ".local/engine/initial_amounts.jsonl";
const DEFAULT_DRAWS: usize = 4000;
const DEFAULT_SEED: u64 = 1;

pub fn run(args: &[String]) -> Result<(), String> {
    let options = options::parse(args, DEFAULT_OUTPUT, &["--items", "--draws", "--seed"])?;
    let draws: usize = options
        .extra
        .get("--draws")
        .map_or(Ok(DEFAULT_DRAWS), |d| d.parse())
        .map_err(|e| format!("--draws: {e}"))?;
    let seed: u64 = options
        .extra
        .get("--seed")
        .map_or(Ok(DEFAULT_SEED), |s| s.parse())
        .map_err(|e| format!("--seed: {e}"))?;
    let wanted = options.extra.get("--items").ok_or("--items is required")?;
    let loaded =
        load_world(&script_sources(&options.install, &options.mods)).map_err(|e| e.to_string())?;
    let mut rng = WorldRng::from_seed(seed);
    let mut lines = Vec::new();
    for full_type in wanted.split(',') {
        let item = loaded
            .items
            .catalog
            .get(full_type)
            .ok_or(format!("no item {full_type}"))?;
        let container = item
            .components()
            .iter()
            .find(|c| c.kind == ComponentKind::FluidContainer)
            .ok_or(format!("{full_type} has no fluid container"))?;
        let range = initial_amount_range(container);
        let values: Vec<String> = (0..draws)
            .map(|_| f64::from(range.draw(&mut rng)).to_string())
            .collect();
        lines.push(json::object(&[
            ("full".to_owned(), json::string(full_type)),
            ("min".to_owned(), f64::from(range.min).to_string()),
            ("max".to_owned(), f64::from(range.max).to_string()),
            ("draws".to_owned(), format!("[{}]", values.join(","))),
        ]));
    }
    write_lines(&options.output, lines.iter().map(String::as_str))?;
    eprintln!(
        "probe initial-amounts: {} items, {draws} draws each, seed {seed}",
        lines.len()
    );
    Ok(())
}
