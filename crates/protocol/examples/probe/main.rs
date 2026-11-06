//! Engine-side harness probe of `pz-protocol` (harness `protocol_codec`).
//!
//! ```text
//! cargo run -p pz-protocol --release --example protocol_probe -- CAPTURE_DIR [--json OUT] [--expect FILE]
//! ```
//!
//! Reads `datagrams.jsonl` of a proxy capture, decodes and re-encodes every datagram, connection message and game
//! packet, checks the download and chunk streams, prints the per-type coverage table and writes the same JSON as
//! `python3 tools/protocol/roundtrip.py CAPTURE_DIR --json OUT`. `--expect` checks the per-type counts against
//! a file of `tools/protocol/expected/`. Exit status 1 when anything failed to re-encode or an expectation is missed.

mod analysis;
mod capture;
mod expect;
mod report;
mod stream_checks;

use std::path::PathBuf;
use std::process::ExitCode;

struct Options {
	capture: PathBuf,
	json_out: Option<PathBuf>,
	expect: Option<PathBuf>,
}

fn parse_args(args: &[String]) -> Result<Options, String> {
	let mut capture = None;
	let mut json_out = None;
	let mut expect = None;
	let mut iter = args.iter();
	while let Some(arg) = iter.next() {
		match arg.as_str() {
			"--json" => json_out = Some(PathBuf::from(iter.next().ok_or("--json needs a path")?)),
			"--expect" => expect = Some(PathBuf::from(iter.next().ok_or("--expect needs a path")?)),
			other if capture.is_none() => capture = Some(PathBuf::from(other)),
			other => return Err(format!("unexpected argument {other}")),
		}
	}
	Ok(Options {
		capture: capture.ok_or("usage: protocol_probe CAPTURE_DIR [--json OUT] [--expect FILE]")?,
		json_out,
		expect,
	})
}

fn run(args: &[String]) -> Result<bool, String> {
	let options = parse_args(args)?;
	let rows = capture::load_capture(&options.capture)?;
	let analysis = analysis::analyze(&rows);
	let json = report::build(&analysis);
	report::print_report(&analysis, &json["streams"]);
	if let Some(path) = &options.json_out {
		let text = serde_json::to_string_pretty(&json).map_err(|e| e.to_string())?;
		std::fs::write(path, text + "\n")
			.map_err(|e| format!("cannot write {}: {e}", path.display()))?;
	}
	let mut reached = analysis.mismatch_total() == 0;
	if let Some(path) = &options.expect {
		let problems = expect::differences(&analysis, path)?;
		println!(
			"expectation {}: {}",
			path.display(),
			if problems.is_empty() {
				"reached".to_owned()
			} else {
				format!("{} differences", problems.len())
			}
		);
		for problem in &problems {
			println!("  expected: {problem}");
		}
		reached &= problems.is_empty();
	}
	Ok(reached)
}

fn main() -> ExitCode {
	let args: Vec<String> = std::env::args().skip(1).collect();
	match run(&args) {
		Ok(true) => ExitCode::SUCCESS,
		Ok(false) => ExitCode::FAILURE,
		Err(message) => {
			eprintln!("protocol_probe: {message}");
			ExitCode::from(2)
		}
	}
}
