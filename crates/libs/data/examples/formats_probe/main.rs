//! Engine-side harness probe of `pz-data` for the small engine-read formats (profanity, workshop tags, tracer files, sprite
//! padding).
//!
//! ```text
//! cargo run -p pz-data --example formats_probe -- misc [--install DIR] [--out FILE] [--cases FILE]
//! ```
//!
//! Each probe writes the dump of the harness of the same area (`tools/parity/data_misc_formats`); line formats are in
//! each harness README. Without `--install`, the install is the oracle copy named in `.local/config.toml`.

mod misc;

use std::process::ExitCode;

use pz_probe_kit::{dump, options as probe_options, ordered::Json};

fn main() -> ExitCode {
	let args: Vec<String> = std::env::args().skip(1).collect();
	let result = match args.first().map(String::as_str) {
		Some("misc") => misc::run(&args[1..]),
		_ => {
			Err("usage: formats_probe misc [--install DIR] [--out FILE] [--cases FILE]".to_owned())
		}
	};
	match result {
		Ok(()) => ExitCode::SUCCESS,
		Err(message) => {
			eprintln!("formats_probe: {message}");
			ExitCode::FAILURE
		}
	}
}
