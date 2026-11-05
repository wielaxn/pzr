//! Probe `map-noise`: the zombie intensity of every chunk of every cell with the noise mask on, for each seed text
//! (harness `map_noise`, format in `tools/parity/map_noise/README.md`; rule: spec `spec/data/map-files.md` Z3).
//!
//! ```text
//! probe map-noise --seeds SEED[,SEED...] [--install DIR] [--out FILE]
//! ```

use pz_data::maps::grid::{CELL_CHUNKS, CHUNKS_PER_CELL};
use pz_data::maps::{
	DEFAULT_MAP_SETTING, IntensityNoise, MetaGrid, chunk_intensity, maps_root, open_map_folders,
};
use pz_probe_kit::json;

use crate::dump::write_lines;
use crate::options;

const DEFAULT_OUTPUT: &str = ".local/engine/map_noise.jsonl";

pub fn run(args: &[String]) -> Result<(), String> {
	let options = options::parse(args, DEFAULT_OUTPUT, &["--seeds"])?;
	let seeds = options.extra.get("--seeds").ok_or("--seeds is required")?;
	let found = open_map_folders(DEFAULT_MAP_SETTING, &[maps_root(&options.install)])
		.map_err(|e| e.to_string())?;
	let grid = MetaGrid::load(found.folders);
	let mut cells: Vec<(i32, i32)> = grid.cells.keys().copied().collect();
	cells.sort_by_key(|c| (c.1, c.0));
	let mut lines = Vec::new();
	for seed in seeds.split(',') {
		let mut noise = IntensityNoise::stock(seed);
		let (mut stored_total, mut cut_total) = (0usize, 0usize);
		for &cell in &cells {
			let mut hex = String::with_capacity(CHUNKS_PER_CELL * 2);
			for index in 0..CHUNKS_PER_CELL as i32 {
				let chunk = (index % CELL_CHUNKS, index / CELL_CHUNKS);
				let stored = chunk_intensity(&grid, cell, chunk);
				let value = noise.masked_intensity(stored, cell, chunk);
				stored_total += usize::from(stored != 0);
				cut_total += usize::from(stored != 0 && value == 0);
				hex.push_str(&format!("{value:02x}"));
			}
			lines.push(object(&[
				("kind", json::string("cell")),
				("seed", json::string(seed)),
				("x", cell.0.to_string()),
				("y", cell.1.to_string()),
				("intensity", json::string(&hex)),
			]));
		}
		lines.push(object(&[
			("kind", json::string("totals")),
			("seed", json::string(seed)),
			("stored_nonzero", stored_total.to_string()),
			("cut", cut_total.to_string()),
		]));
	}
	write_lines(&options.output, lines.iter().map(String::as_str))?;
	eprintln!(
		"probe map-noise: {} lines written to {}",
		lines.len(),
		options.output.display()
	);
	Ok(())
}

fn object(fields: &[(&str, String)]) -> String {
	let fields: Vec<(String, String)> = fields
		.iter()
		.map(|(k, v)| ((*k).to_owned(), v.clone()))
		.collect();
	json::object(&fields)
}
