//! Engine-side harness probes of `pz-assets`: one binary, one module per probe.
//!
//! ```text
//! cargo run -p pz-assets --release --example assets_probe -- texturepacks [--install DIR] [--out FILE]
//! ```
//!
//! `texturepacks` writes one line per sub-texture of every pack in the install's `media/texturepacks`, compared by
//! `tools/parity/data_texturepacks/compare.py` (line format in that harness's README).

mod texturepacks;

use std::process::ExitCode;

fn main() -> ExitCode {
	let args: Vec<String> = std::env::args().skip(1).collect();
	let result = match args.first().map(String::as_str) {
		Some("texturepacks") => texturepacks::run(&args[1..]),
		_ => Err("usage: probe texturepacks [--install DIR] [--out FILE]".to_owned()),
	};
	match result {
		Ok(()) => ExitCode::SUCCESS,
		Err(message) => {
			eprintln!("probe: {message}");
			ExitCode::FAILURE
		}
	}
}
