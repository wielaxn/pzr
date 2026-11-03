//! Engine-side harness probes of `pz-data` for the file formats of options, translations, appearance, radio, misc
//! formats and mod layout: one binary, one module per probe.
//!
//! ```text
//! cargo run -p pz-data --example formats_probe -- <options|...> [--install DIR] [--out FILE] [--cases FILE]
//! ```
//!
//! Each probe writes the dump of the harness of the same area (`tools/parity/data_options`, ...); line formats are in
//! each harness README. Without `--install`, the install is the oracle copy named in `.local/config.toml`.

mod appearance;
mod misc;
mod mods;
mod options;
mod radio;
mod translations;

use std::process::ExitCode;

use pz_probe_kit::{dump, json, options as probe_options};

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let result = match args.first().map(String::as_str) {
        Some("appearance") => appearance::run(&args[1..]),
        Some("options") => options::run(&args[1..]),
        Some("translations") => translations::run(&args[1..]),
        Some("radio") => radio::run(&args[1..]),
        Some("mods") => mods::run(&args[1..]),
        Some("misc") => misc::run(&args[1..]),
        _ => Err(
            "usage: formats_probe <options|translations|radio|mods|misc|appearance> [--install DIR] [--out FILE] [--cases FILE]".to_owned(),
        ),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("formats_probe: {message}");
            ExitCode::FAILURE
        }
    }
}
