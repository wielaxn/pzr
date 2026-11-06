//! Engine-side harness probes of `pz-items`: one binary, one module per probe.
//!
//! ```text
//! cargo run -p pz-items --release --example items_probe -- <items|initial-amounts|moveable-weights> [--install DIR] [--out FILE] [--mod ID=MOD_FOLDER ...]
//!                                                          [--sandbox-vars FILE | --discomfort-factor F (items)]
//! ```
//!
//! `items` writes the dump that `tools/parity/data_items/compare.py` compares with the golden `items_dump`
//! (line format in that harness's README); `initial-amounts` writes draws of the initial fluid amount for a
//! statistical comparison; `moveable-weights --items FULL,FULL` writes the weight the moveable rule gives listed
//! items (`--out`, default `.local/engine/moveable_weights.jsonl`). Without `--install`, the install is the oracle
//! copy named in `.local/config.toml`.

mod initial_amounts;
mod items;
mod moveable_weights;

use std::process::ExitCode;

use pz_probe_kit::{dump, options, ordered::Json};

fn main() -> ExitCode {
	let args: Vec<String> = std::env::args().skip(1).collect();
	let result = match args.first().map(String::as_str) {
        Some("items") => items::run(&args[1..]),
        Some("initial-amounts") => initial_amounts::run(&args[1..]),
        Some("moveable-weights") => moveable_weights::run(&args[1..]),
        _ => Err("usage: items_probe <items|initial-amounts|moveable-weights> [--install DIR] [--out FILE] [--mod ID=MOD_FOLDER ...]".to_owned()),
    };
	match result {
		Ok(()) => ExitCode::SUCCESS,
		Err(message) => {
			eprintln!("probe: {message}");
			ExitCode::FAILURE
		}
	}
}
