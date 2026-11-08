//! Engine-side harness probes of `pz-data-characters`: one binary, one module per probe.
//!
//! ```text
//! cargo run -p pz-data-characters --example data_characters_probe -- <animsets|xml-inherit> [--install DIR] [--out FILE] [--cases DIR]
//! ```
//!
//! `xml-inherit` writes the dump of `tools/parity/xml_inherit` (line format in the harness README). Without `--install`, the
//! install is the oracle copy named in `.local/config.toml` (`[install] oracle`).

mod animsets;
mod xml_inherit;

use std::process::ExitCode;

use pz_probe_kit::{dump, options};

fn main() -> ExitCode {
	let args: Vec<String> = std::env::args().skip(1).collect();
	let result = match args.first().map(String::as_str) {
		Some("animsets") => animsets::run(&args[1..]),
		Some("xml-inherit") => xml_inherit::run(&args[1..]),
		_ => Err(
			"usage: data_characters_probe <animsets|xml-inherit> [--install DIR] [--out FILE] [--cases DIR]"
				.to_owned(),
		),
	};
	match result {
		Ok(()) => ExitCode::SUCCESS,
		Err(message) => {
			eprintln!("data_characters_probe: {message}");
			ExitCode::FAILURE
		}
	}
}
