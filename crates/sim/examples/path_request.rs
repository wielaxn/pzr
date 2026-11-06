//! Headless example: two characters ask for a route over the real map and get the answers a few updates later.
//!
//! ```text
//! cargo run -p pz-sim --release --example path_request -- [--save DIR] [--erosion off]
//! ```
//!
//! The world is built from the install named in `.local/config.toml` (and from a save folder when `--save` is given), the squares
//! round the stairs of a building are loaded, and a zombie and a player ask for the way up the stairs (spec navigation N13). The
//! world runs five updates; the answers are handed back in the Nav phase of the third.

use std::path::PathBuf;
use std::process::ExitCode;

use pz_core::GameTime;
use pz_entities::{PlayerKind, ZombieKind};
use pz_probe_kit::config::{oracle_install, repo_root};
use pz_sim::{HookPoint, Phase, SimMode, World, WorldConfig, WorldSetup};
use pz_world::{ErosionSetup, SquareArea, SquarePos, WorldBuilder, WorldLoad, WorldRecipe};

/// The foot of a stairs of the stock map and the landing above it, one level up (spec navigation N13, case `map_levels` B).
const START: (i32, i32, i32) = (10915, 9750, 0);
const GOAL: (i32, i32, i32) = (10908, 9750, 1);
/// Squares loaded round the stairs.
const LOAD_RADIUS_SQUARES: i32 = 40;
const UPDATES: u64 = 5;

fn main() -> ExitCode {
	match run(&std::env::args().skip(1).collect::<Vec<_>>()) {
		Ok(()) => ExitCode::SUCCESS,
		Err(message) => {
			eprintln!("path_request: {message}");
			ExitCode::from(2)
		}
	}
}

fn run(args: &[String]) -> Result<(), String> {
	let mut map = WorldBuilder::build(recipe_from(args)?).map_err(|e| e.message)?;
	map.ensure_area(SquareArea::around(START.0, START.1, LOAD_RADIUS_SQUARES));
	let mut world = World::with_setup(
		WorldConfig {
			mode: SimMode::Server,
			seed: 1,
			start_time: GameTime::default(),
		},
		WorldSetup {
			terrain: Some(Box::new(map)),
			..WorldSetup::default()
		},
	);
	let walker = world.entities_mut().spawn::<ZombieKind, _>(());
	let survivor = world.entities_mut().spawn::<PlayerKind, _>(());
	let (start, goal) = (SquarePos::from(START), SquarePos::from(GOAL));
	let tickets = [
		world
			.request_path(walker, start, goal)
			.map_err(|e| e.to_string())?,
		world
			.request_path(survivor, start, goal)
			.map_err(|e| e.to_string())?,
	];
	world.on(
		HookPoint::AfterPhase(Phase::Nav),
		Box::new(|ctx| {
			for answered in ctx.paths.take_answered() {
				println!(
					"update {}: ticket {} answered",
					ctx.tick.0,
					answered.ticket.number()
				);
			}
		}),
	);
	world.run_ticks(UPDATES);
	for (who, ticket) in [("zombie", tickets[0]), ("player", tickets[1])] {
		match world.take_path_answer(ticket) {
			Some(pz_nav::PathAnswer::Found(route)) => {
				println!(
					"{who}: {:.3} squares, {} corner points",
					route.length,
					route.points.len()
				);
				for point in &route.points {
					println!(
						"  ({:.1}, {:.1}) level {} flags {}",
						point.x, point.y, point.level, point.flags.0
					);
				}
			}
			other => println!("{who}: {other:?}"),
		}
	}
	Ok(())
}

fn recipe_from(args: &[String]) -> Result<WorldRecipe, String> {
	let install = oracle_install().map_err(|reason| format!("no install: {reason}"))?;
	let mut erosion = ErosionSetup::default_in(&repo_root());
	let mut save = None;
	let mut rest = args.iter();
	while let Some(argument) = rest.next() {
		match argument.as_str() {
			"--save" => save = Some(PathBuf::from(rest.next().ok_or("--save needs a folder")?)),
			"--erosion" if rest.next().map(String::as_str) == Some("off") => {
				erosion.draw_table = PathBuf::from("/nonexistent/draw-table.bin");
			}
			other => return Err(format!("unknown option {other}")),
		}
	}
	let mut recipe = WorldRecipe::new(install, erosion);
	recipe.save = save;
	Ok(recipe)
}
