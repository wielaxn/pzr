//! Engine-side harness probe of `pz-erosion`, for harness `data_erosion` (formats in
//! `tools/parity/data_erosion/README.md`; rules: spec `spec/data/erosion.md`).
//!
//! ```text
//! erosion_probe erosion --input FILE --out FILE [--draw-table FILE] [--install DIR]
//! ```
//!
//! Reads the harness input (one JSON object per line: cases, chunks with squares, calendar years, clock combinations)
//! and writes one output line for each request, in input order. The plant picture cycle starts fresh at every
//! `case` line.

mod lines;
mod run;

use std::process::ExitCode;

use pz_probe_kit::options;

const DEFAULT_OUTPUT: &str = ".local/engine/data_erosion/output.jsonl";
const INPUT_FLAG: &str = "--input";
const DRAW_TABLE_FLAG: &str = "--draw-table";
const USAGE: &str =
	"usage: erosion_probe erosion --input FILE --out FILE [--draw-table FILE] [--install DIR]";

fn main() -> ExitCode {
	let args: Vec<String> = std::env::args().skip(1).collect();
	let result = match args.first().map(String::as_str) {
		Some("erosion") => {
			options::parse(&args[1..], DEFAULT_OUTPUT, &[INPUT_FLAG, DRAW_TABLE_FLAG])
				.and_then(|options| run::run(&options))
		}
		_ => Err(USAGE.to_owned()),
	};
	match result {
		Ok(()) => ExitCode::SUCCESS,
		Err(message) => {
			eprintln!("erosion_probe: {message}");
			ExitCode::FAILURE
		}
	}
}
