//! Engine-side harness probes of `pz-data-text`: one binary, one module per probe.
//!
//! ```text
//! cargo run -p pz-data-text --example data_text_probe -- <translations|radio> [--install DIR] [--out FILE] [--cases FILE]
//! ```
//!
//! Each probe writes the dump of the harness of the same area (`tools/parity/data_translations`, `data_radio`); line formats are in
//! each harness README. Without `--install`, the install is the oracle copy named in `.local/config.toml`.

mod radio;
mod translations;

use std::process::ExitCode;

use pz_probe_kit::{dump, options as probe_options, ordered::Json};

fn main() -> ExitCode {
	let args: Vec<String> = std::env::args().skip(1).collect();
	let result = match args.first().map(String::as_str) {
		Some("translations") => translations::run(&args[1..]),
		Some("radio") => radio::run(&args[1..]),
		_ => Err(
			"usage: data_text_probe <translations|radio> [--install DIR] [--out FILE] [--cases FILE]"
				.to_owned(),
		),
	};
	match result {
		Ok(()) => ExitCode::SUCCESS,
		Err(message) => {
			eprintln!("data_text_probe: {message}");
			ExitCode::FAILURE
		}
	}
}
