//! Harness probe for `audio_banks`: starts the Fmod backend with a no-sound output, loads the five banks of an install, and
//! writes what the engine sees as JSON lines. The compare script sets it against the golden listing of the spec writer.
//!
//! Usage: `banks_probe --install DIR --out FILE [--script-events FILE]`
//!
//! Silence: this probe always asks for the no-sound, non-real-time output, whatever `PZR_AUDIO` says, so it can never open a
//! sound device. The launcher script also gives it an unreachable sound server (`tools/parity/audio_banks/run_probe.py`).
//! Lines written: `summary`, one `event` per event with a path, one `bus`, `vca` and `global` per entry, `script_events` when
//! a list of the sound scripts' event names is given, and `session` (a short silent play-through with the counters).

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use pz_audio::{
	BackendInfo, EventCatalogue, FmodBackend, FmodOutput, FmodSettings, FrameInfo, Placement,
	SoundBackend, StopMode, bank_paths, natives_folder,
};
use serde_json::{Value, json};

/// An event that every build of the pinned banks holds, used for the short play-through.
const SESSION_EVENT: &str = "event:/UI/Click";
const SESSION_VCA: &str = "vca:/Settings_Music";
const SESSION_GLOBAL: &str = "RainIntensity";

/// Frames the play-through updates.
const SESSION_FRAMES: u32 = 5;

struct Options {
	install: PathBuf,
	out: PathBuf,
	script_events: Option<PathBuf>,
}

fn parse_options() -> Result<Options, String> {
	let mut install = None;
	let mut out = None;
	let mut script_events = None;
	let mut args = std::env::args().skip(1);
	while let Some(flag) = args.next() {
		let value = args.next().ok_or(format!("{flag} needs a value"))?;
		match flag.as_str() {
			"--install" => install = Some(PathBuf::from(value)),
			"--out" => out = Some(PathBuf::from(value)),
			"--script-events" => script_events = Some(PathBuf::from(value)),
			other => return Err(format!("unknown option {other}")),
		}
	}
	Ok(Options {
		install: install.ok_or("--install DIR is required")?,
		out: out.ok_or("--out FILE is required")?,
		script_events,
	})
}

fn f(value: f32) -> f64 {
	f64::from(value)
}

fn describe_info(info: &BackendInfo) -> Value {
	let fmod = info.fmod.as_ref();
	json!({
		"version": fmod.map(|fmod| fmod.version.clone()),
		"build": fmod.map(|fmod| fmod.build),
		"output": fmod.map(|fmod| format!("{:?}", fmod.output)),
	})
}

fn event_line(event: &pz_audio::EventInfo) -> Value {
	let parameters: Vec<Value> = event
		.parameters
		.iter()
		.map(|parameter| {
			json!({
				"name": parameter.name,
				"kind": format!("{:?}", parameter.kind),
				"flags": parameter.flags.0,
				"min": f(parameter.minimum),
				"max": f(parameter.maximum),
				"default": f(parameter.default),
			})
		})
		.collect();
	json!({
		"kind": "event", "path": event.path, "is3d": event.is_3d, "oneshot": event.is_one_shot,
		"snapshot": event.is_snapshot, "stream": event.is_stream, "sustain": event.has_sustain_point,
		"length_ms": event.length_ms, "min_distance": f(event.min_distance), "max_distance": f(event.max_distance),
		"parameters": parameters,
	})
}

fn catalogue_lines(catalogue: &EventCatalogue) -> Vec<Value> {
	let mut events: Vec<_> = catalogue.events().collect();
	events.sort_by(|a, b| a.path.cmp(&b.path));
	let mut lines: Vec<Value> = events.into_iter().map(event_line).collect();
	lines.extend(catalogue.bus_paths().map(|path| json!({"kind": "bus", "path": path})));
	lines.extend(catalogue.vca_paths().map(|path| json!({"kind": "vca", "path": path})));
	for parameter in catalogue.global_parameters() {
		lines.push(json!({
			"kind": "global", "name": parameter.name, "type": format!("{:?}", parameter.kind), "flags": parameter.flags.0,
			"min": f(parameter.minimum), "max": f(parameter.maximum), "default": f(parameter.default),
		}));
	}
	lines
}

fn script_events_line(
	catalogue: &EventCatalogue,
	path: &Path,
) -> Result<Value, String> {
	let text = fs::read_to_string(path)
		.map_err(|error| format!("cannot read {}: {error}", path.display()))?;
	let names: BTreeSet<&str> =
		text.lines().map(str::trim).filter(|line| !line.is_empty()).collect();
	let missing: Vec<&str> =
		names.iter().copied().filter(|name| !catalogue.has_script_event(name)).collect();
	Ok(json!({
		"kind": "script_events", "distinct": names.len(),
		"resolved": names.len() - missing.len(), "unresolved": missing,
	}))
}

fn session_line(backend: &mut FmodBackend) -> Value {
	let click = backend.play(SESSION_EVENT, Placement::Screen, &[]);
	backend.set_vca(SESSION_VCA, 0.25);
	backend.set_global(SESSION_GLOBAL, 0.75);
	for _ in 0..SESSION_FRAMES {
		backend.update(FrameInfo {
			elapsed_ms: 16,
		});
	}
	let playing_after_updates = backend.is_playing(click);
	backend.stop(click, StopMode::Immediate);
	let stopped = !backend.is_playing(click);
	// The audio thread works through its queue on its own time; ending it first makes the counters final.
	backend.shutdown();
	let stats = backend.stats();
	json!({
		"kind": "session", "event": SESSION_EVENT, "playing_after_updates": playing_after_updates, "stopped": stopped,
		"dropped_commands": stats.dropped_commands, "command_errors": stats.command_errors,
		"unknown_events": stats.unknown_events, "updates": stats.updates, "last_error": backend.last_error(),
	})
}

fn run(options: &Options) -> Result<Vec<Value>, String> {
	let settings = FmodSettings {
		natives_dir: natives_folder(&options.install),
		output: FmodOutput::NoSoundNonRealTime,
		trace_file: None,
	};
	let mut backend =
		FmodBackend::start(&settings).map_err(|error| format!("FMOD did not start: {error}"))?;
	let paths = bank_paths(&options.install);
	let started = std::time::Instant::now();
	let report = backend.load_banks(&paths);
	// pzr:dev D018 the bank load time goes to stderr, not the summary line, so two runs write equal files
	// The time goes to the log, not the file: the file must be the same on every run (the trees are compared byte for byte).
	eprintln!("banks_probe: banks loaded in {:.0} ms", started.elapsed().as_secs_f64() * 1000.0);
	let counts = report.counts;
	let mut lines = vec![json!({
		"kind": "summary", "backend": describe_info(&backend.info()),
		"banks_loaded": report.loaded_count(),
		"bank_errors": report.banks.iter().filter_map(|bank| bank.error.clone()).collect::<Vec<_>>(),
		"banks": counts.banks, "events": counts.events, "snapshots": counts.snapshots,
		"pathless_events": counts.pathless_events, "buses": counts.buses, "vcas": counts.vcas,
		"strings": counts.strings, "global_parameters": counts.global_parameters,
	})];
	let catalogue = backend.catalogue();
	lines.extend(catalogue_lines(&catalogue));
	if let Some(path) = &options.script_events {
		lines.push(script_events_line(&catalogue, path)?);
	}
	lines.push(session_line(&mut backend));
	Ok(lines)
}

fn write_lines(
	path: &Path,
	lines: &[Value],
) -> Result<(), String> {
	if let Some(folder) = path.parent() {
		fs::create_dir_all(folder)
			.map_err(|error| format!("cannot create {}: {error}", folder.display()))?;
	}
	let text: String = lines.iter().map(|line| format!("{line}\n")).collect();
	fs::write(path, text).map_err(|error| format!("cannot write {}: {error}", path.display()))
}

fn main() -> ExitCode {
	let outcome = parse_options().and_then(|options| {
		let lines = run(&options)?;
		write_lines(&options.out, &lines)?;
		println!("wrote {} lines to {}", lines.len(), options.out.display());
		Ok(())
	});
	match outcome {
		Ok(()) => ExitCode::SUCCESS,
		Err(message) => {
			eprintln!("banks_probe: {message}");
			ExitCode::FAILURE
		}
	}
}
