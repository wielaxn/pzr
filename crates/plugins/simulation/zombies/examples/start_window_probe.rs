//! The zombies of a new game's chunk window over the real map: for each start place, how many zombies the population makes in the 13 by 13 chunk window
//! over many world seeds, and how many zombies the zombie-free start kept out (spec/sim/live-start.md LS11, LS19).
//!
//! `cargo run --release --example start_window_probe -- --install DIR [--seeds N]` prints one line for each place: the chunks of the window with a stored
//! intensity above zero, the mean, least and most zombies, the mean per such chunk, and the mean number kept out of the start's zombie-free place. The stock's
//! counts at these places are in the line's tail.

use std::collections::BTreeSet;
use std::process::ExitCode;

use pz_entities::hecs::World;
use pz_options::SandboxVariables;
use pz_probe_kit::{config, options};
use pz_world::view::{ChunkPos, SquarePos};
use pz_world::{
	ChunkWindow, ErosionSetup, SpawnRemoval, WorldBuilder, WorldLoad, WorldMap, WorldRecipe,
	ZombieFreePlace, area_of_chunk,
};
use pz_zombies::Population;
use pz_zombies::headless::update_population_directly;
use pz_zombies::logic::population::{LoadedAreaShape, PopulationEnv};
use pz_zombies::logic::tunables::ZombieTunables;

const SEEDS_FLAG: &str = "--seeds";
const WINDOW_WIDTH: i32 = 13;
const INTENSITY_REACH_CHUNKS: i32 = 30;
const FIRST_UPDATE_HOURS: f64 = 2.0;
/// The start places of the stock's three default-option starts (`s0-base`, `s0-police`, `s0-doctor_nozombies`) with the zombies each one had.
const STOCK_STARTS: [((i32, i32), u32); 3] =
	[((10718, 9989), 18), ((10820, 9419), 24), ((10863, 10042), 40)];

fn main() -> ExitCode {
	let args: Vec<String> = std::env::args().skip(1).collect();
	match run(&args) {
		Ok(()) => ExitCode::SUCCESS,
		Err(message) => {
			eprintln!("start_window_probe: {message}");
			ExitCode::from(2)
		}
	}
}

fn run(args: &[String]) -> Result<(), String> {
	let parsed = options::parse(args, ".local/engine/start_window", &[SEEDS_FLAG])?;
	let seeds: u64 = parsed
		.extra
		.get(SEEDS_FLAG)
		.map_or(Ok(40), |text| text.parse())
		.map_err(|_| "--seeds needs a number")?;
	let erosion = ErosionSetup::default_in(&config::repo_root());
	let mut map = WorldBuilder::build(WorldRecipe::new(&parsed.install, erosion))
		.map_err(|error| error.message)?;
	for (place, stock) in STOCK_STARTS {
		measure(&mut map, place, seeds, stock);
	}
	Ok(())
}

struct Counts {
	made: Vec<usize>,
	kept_out: Vec<usize>,
}

fn measure(
	map: &mut WorldMap,
	place: (i32, i32),
	seeds: u64,
	stock: u32,
) {
	let window = ChunkWindow::around_square(place.0, place.1, WINDOW_WIDTH);
	for chunk in window.requested_chunks(None) {
		map.ensure_area(area_of_chunk(chunk));
	}
	let loaded: BTreeSet<ChunkPos> = window.requested_chunks(None).into_iter().collect();
	let free = ZombieFreePlace::for_start(
		&*map,
		SquarePos::new(place.0, place.1, 0),
		SpawnRemoval::AroundBuilding,
	);
	let mut counts = Counts {
		made: Vec::new(),
		kept_out: Vec::new(),
	};
	let mut non_zero = 0;
	for seed in 0..seeds {
		let shape = LoadedAreaShape {
			west: WINDOW_WIDTH / 2,
			east: WINDOW_WIDTH / 2,
			north: WINDOW_WIDTH / 2,
			south: WINDOW_WIDTH / 2,
		};
		let reading = (place, WINDOW_WIDTH / 2 + INTENSITY_REACH_CHUNKS);
		let mut population =
			Population::from_sandbox(map, seed + 1, reading, shape, &SandboxVariables::defaults());
		non_zero = loaded
			.iter()
			.filter(|chunk| population.intensity.zombie_intensity(**chunk) > 0)
			.count();
		if let Some(free) = &free {
			population.register_zombie_free(free.clone(), 1);
		}
		let mut entities = World::new();
		let tunables = ZombieTunables::default();
		let env = PopulationEnv {
			world: &*map,
			intensity: population.intensity.as_ref(),
			zombie_tunables: &tunables,
			lore: &population.lore,
		};
		let report = update_population_directly(
			&mut entities,
			&mut population.system,
			&env,
			(FIRST_UPDATE_HOURS, &loaded),
		);
		counts.made.push(entities.len() as usize);
		counts.kept_out.push(report.kept_out);
	}
	print_line(place, non_zero, &counts, stock);
}

fn print_line(
	place: (i32, i32),
	non_zero: usize,
	counts: &Counts,
	stock: u32,
) {
	let mean = |values: &[usize]| values.iter().sum::<usize>() as f64 / values.len().max(1) as f64;
	let (least, most) =
		(counts.made.iter().min().unwrap_or(&0), counts.made.iter().max().unwrap_or(&0));
	println!(
		"{place:?}: {non_zero} chunks with intensity; zombies mean {:.1} (least {least}, most {most}), {:.2} per such chunk; kept out of the start's place {:.1}; the stock's start here had {stock}",
		mean(&counts.made),
		mean(&counts.made) / non_zero.max(1) as f64,
		mean(&counts.kept_out),
	);
}
