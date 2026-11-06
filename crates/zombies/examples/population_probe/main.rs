//! Parity probe of the zombie population over the real map: replays the stock server's population runs (`.local/golden/zombies/`
//! labels `B_`, `M_`, `R_`, `H_`, `T_`, `PM_`, `PQ_`, `PR_`, `PC_`, `PP_`, `PT_`) on the Rust population and writes the censuses in the
//! oracle's own line format, so that the research checker `tests/oracle/sim/check_population.py` reads them unchanged.
//!
//! ```text
//! population_probe --scenarios FILE --out DIR [--replicates N] [--only LABEL,...]
//! ```
//!
//! A scenario line (written by `tools/parity/zombie_population/compare.py --prepare` from the golden run) holds the label, the seed
//! text, the sandbox options, whether the zombie-free noise is on, and the steps in the order the oracle ran them: `census` (the world
//! age, the chunks loaded at that moment, the chunks the census lists, the player), `clear` (remove every zombie), `modify` (hurt and
//! move every third zombie), `console` (a console command at an age) and `horde`. Each census is written as `chunk` and `z` lines of
//! set `tag` in `DIR/r<k>/<label>-engine-run/lines.jsonl` and as an event in `events.jsonl`, for replicate `k`.

mod census;
mod replay;
mod scenario;

use std::path::PathBuf;
use std::process::ExitCode;

use pz_probe_kit::{config, files, options};
use pz_world::zombie_map::IntensityMask;
use pz_world::{ErosionSetup, WorldBuilder, WorldMap, WorldRecipe};

const DEFAULT_OUTPUT: &str = ".local/engine/zombie_population";
const SCENARIOS_FLAG: &str = "--scenarios";
const REPLICATES_FLAG: &str = "--replicates";
const ONLY_FLAG: &str = "--only";

fn main() -> ExitCode {
	let args: Vec<String> = std::env::args().skip(1).collect();
	match run(&args) {
		Ok(()) => ExitCode::SUCCESS,
		Err(message) => {
			eprintln!("population_probe: {message}");
			ExitCode::from(2)
		}
	}
}

fn run(args: &[String]) -> Result<(), String> {
	let parsed = options::parse(
		args,
		DEFAULT_OUTPUT,
		&[SCENARIOS_FLAG, REPLICATES_FLAG, ONLY_FLAG],
	)?;
	let scenarios_path = parsed
		.extra
		.get(SCENARIOS_FLAG)
		.map(PathBuf::from)
		.unwrap_or_else(|| parsed.output.join("scenarios.jsonl"));
	let replicates: u64 = parsed
		.extra
		.get(REPLICATES_FLAG)
		.map_or(Ok(1), |text| text.parse())
		.map_err(|_| "--replicates needs a number")?;
	let only: Vec<&str> = parsed
		.extra
		.get(ONLY_FLAG)
		.map(|text| text.split(',').collect())
		.unwrap_or_default();
	let lines = files::read_json_lines(&scenarios_path)
		.ok_or_else(|| format!("no scenarios at {}", scenarios_path.display()))?;
	let scenarios: Vec<scenario::Scenario> = lines
		.iter()
		.map(scenario::Scenario::read)
		.collect::<Result<_, _>>()?;
	let mut world = build_world(&parsed.install)?;
	let masks = Masks::new();
	for scenario in scenarios
		.iter()
		.filter(|s| only.is_empty() || only.contains(&s.label.as_str()))
	{
		for replicate in 0..replicates {
			let written = replay::replay(&mut world, &masks, scenario, replicate)?;
			let folder = parsed
				.output
				.join(format!("r{replicate}"))
				.join(format!("{}-engine-run", scenario.label));
			census::write(&folder, &written)?;
			println!(
				"{} r{replicate}: {} censuses",
				scenario.label,
				written.censuses.len()
			);
		}
	}
	Ok(())
}

fn build_world(install: &std::path::Path) -> Result<WorldMap, String> {
	let erosion = ErosionSetup::default_in(&config::repo_root());
	WorldBuilder::build(WorldRecipe::new(install, erosion)).map_err(|error| error.message)
}

/// The noise masks of the seed `pzr`, with the option on and off.
pub struct Masks {
	pub on: IntensityMask,
	pub off: IntensityMask,
}

impl Masks {
	fn new() -> Masks {
		Masks {
			on: IntensityMask::new(pz_core::seed::GOLDEN_SEED_TEXT, true),
			off: IntensityMask::new(pz_core::seed::GOLDEN_SEED_TEXT, false),
		}
	}
}
