//! `cargo run -p pz-modules --example bundle_modules -- --search DIR --out DIR`: the module part of `cargo xtask bundle`. Finds the shipped module
//! folders below `--search` (every `<crate>/lua/modules/<namespace>`), runs the release gate and writes the bundle (`pzr/modules/...` and
//! `pzr/settings/release-files.sha256`) below `--out`. Exit status 1 when the gate finds a problem.

use std::path::PathBuf;
use std::process::ExitCode;

use pz_modules::bundle::{build_bundle, find_module_folders};

fn main() -> ExitCode {
	let args: Vec<String> = std::env::args().skip(1).collect();
	let value = |flag: &str| {
		args.iter()
			.position(|a| a == flag)
			.and_then(|at| args.get(at + 1))
			.map(PathBuf::from)
	};
	let (Some(search), Some(out)) = (value("--search"), value("--out")) else {
		eprintln!("usage: bundle_modules --search DIR --out DIR");
		return ExitCode::from(2);
	};
	let folders = find_module_folders(&search);
	match build_bundle(&folders, &out) {
		Ok(bundle) => {
			println!(
				"{} modules ({}), {} files, hash list written",
				bundle.namespaces.len(),
				bundle.namespaces.join(", "),
				bundle.files
			);
			ExitCode::SUCCESS
		}
		Err(problems) => {
			for problem in problems {
				eprintln!("error: {problem}");
			}
			ExitCode::FAILURE
		}
	}
}
