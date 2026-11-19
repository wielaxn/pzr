//! Runs the item probes of `tests/oracle/items/` on our engine and writes the lines the stock's probe host writes.
//!
//!     cargo run -p pz-lua-api --release --example item_probe -- [options]
//!     python3 tests/oracle/items/check_s1.py --ours .local/scratch/s1_ours.jsonl
//!
//!     --set NAME       the probes to run: `inventory` (the four S1 probes, default), `creation`, `snapshot`, `hooks` or `actions` (the two S2 probes)
//!     --file NAME      run this file of `tests/oracle/items/` instead of a set (repeatable; joined in the order given)
//!     --out FILE       where the lines go (default `.local/scratch/s1_ours.jsonl`)
//!     --list FILE      the surface list (default `.local/lua-api/surface.txt`)
//!     --install DIR    the game install whose Lua is booted (default: `[install] oracle` of `.local/config.toml`)
//!     --sandbox NAME=NUMBER   set a sandbox option before the probe runs (repeatable; `StartYear=3` for the dates)
//!     --log FILE       also write the bridge's log lines (rejected calls, swallowed failures) to this file
//!     --missing        the names the API does not implement answer with a neutral value and are listed at the end (how often each was called)
//!
//! The probes run joined as one chunk under `tests/oracle/items/engine_driver.lua`, which gives them the `ctx` of the stock's driver mod. A
//! section that fails reports a `section_error` line and the run goes on, so one missing name never hides the rest.

// ledger: sim.inventory.create.001, sim.inventory.create.003, sim.inventory.container.001, sim.inventory.container.002, sim.inventory.container.003, sim.inventory.container.004, sim.inventory.container.005, sim.inventory.food.moves.001, sim.inventory.attached.001, sim.inventory.drop.001, sim.inventory.transfer.001, sim.inventory.transfer.002, sim.inventory.pane.001, sim.inventory.worn.001

use std::path::PathBuf;
use std::process::ExitCode;

use pz_core::local_config::{oracle_install, repo_root};
use pz_lua_api::{ProbeFiles, ProbeHost, ProbeSet, SurfaceList};
use pz_probe_kit::dump;

const DEFAULT_LIST: &str = ".local/lua-api/surface.txt";
const DEFAULT_OUT: &str = ".local/scratch/s1_ours.jsonl";

struct Options {
	set: ProbeSet,
	files: Vec<String>,
	out: PathBuf,
	list: PathBuf,
	install: Option<PathBuf>,
	log: Option<PathBuf>,
	sandbox: Vec<(String, f64)>,
	missing: bool,
}

fn parse_options() -> Result<Options, String> {
	let root = repo_root();
	let mut options = Options {
		set: ProbeSet::Inventory,
		files: Vec::new(),
		out: root.join(DEFAULT_OUT),
		list: root.join(DEFAULT_LIST),
		install: None,
		log: None,
		sandbox: Vec::new(),
		missing: false,
	};
	let mut args = std::env::args().skip(1);
	while let Some(flag) = args.next() {
		if flag == "--missing" {
			options.missing = true;
			continue;
		}
		let value = args.next().ok_or(format!("{flag} needs a value"))?;
		match flag.as_str() {
			"--set" => {
				options.set = ProbeSet::from_name(&value).ok_or(format!("no probe set {value}"))?
			}
			"--file" => options.files.push(value),
			"--out" => options.out = PathBuf::from(value),
			"--list" => options.list = PathBuf::from(value),
			"--install" => options.install = Some(PathBuf::from(value)),
			"--log" => options.log = Some(PathBuf::from(value)),
			"--sandbox" => options.sandbox.push(parse_sandbox(&value)?),
			other => return Err(format!("unknown option {other}")),
		}
	}
	Ok(options)
}

/// `NAME=NUMBER`.
fn parse_sandbox(text: &str) -> Result<(String, f64), String> {
	let (name, number) =
		text.split_once('=').ok_or(format!("--sandbox wants NAME=NUMBER, not {text}"))?;
	let number = number.parse().map_err(|_| format!("{number} is not a number"))?;
	Ok((name.to_owned(), number))
}

fn run(options: &Options) -> Result<(), String> {
	let surface = SurfaceList::read_file_or_empty(&options.list).map_err(|e| e.to_string())?;
	if surface.classes.is_empty() {
		return Err(format!(
			"no surface list at {} (run tools/gen_lua_api/gen_lua_api.py)",
			options.list.display()
		));
	}
	let install = match &options.install {
		Some(path) => path.clone(),
		None => oracle_install()?,
	};
	let folder = ProbeFiles::folder_of(&repo_root());
	let files = match options.files.is_empty() {
		true => ProbeFiles::read(&folder, options.set)?,
		false => ProbeFiles::read_named(&folder, &options.files)?,
	};
	let host = match options.missing {
		true => ProbeHost::boot_noting_missing(&install, &surface)?,
		false => ProbeHost::boot(&install, &surface)?,
	};
	for (name, number) in &options.sandbox {
		host.set_sandbox_number(name, *number)?;
	}
	print!("{}", host.boot_report().summary());
	let run = host.run(&files.driver_source, &files.joined_source)?;
	dump::write_lines(&options.out, run.lines.iter().map(String::as_str))?;
	if let Some(path) = &options.log {
		dump::write_lines(path, run.log.iter().map(String::as_str))?;
	}
	for (name, count) in host.missing_names_called() {
		println!("missing name called {count} times: {name}");
	}
	println!(
		"wrote {} lines to {} ({} bridge log lines)",
		run.lines.len(),
		options.out.display(),
		run.log.len()
	);
	Ok(())
}

fn main() -> ExitCode {
	match parse_options().and_then(|options| run(&options)) {
		Ok(()) => ExitCode::SUCCESS,
		Err(message) => {
			eprintln!("item_probe: {message}");
			ExitCode::FAILURE
		}
	}
}
