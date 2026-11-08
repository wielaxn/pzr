//! F5: a thump needs a zombie that makes one. Thumps arrive as reports from the client that owns the zombie, so the engine has no pace of
//! its own; the one rule it holds is that a crawler never thumps. This scene reports `reports` thumps of a zombie kind on a window
//! and counts the noises and the damage that follow; a kind that makes no noise and no damage is a kind that never thumps.

use pz_actors::placement::Facing;
use pz_world::fake::FlatObject;
use pz_world::{ObjectKind, SquarePos};
use pz_zombies::headless::ZombieWorld;
use pz_zombies::{FightReports, ThumpReport};
use serde_json::{Value, json};

use super::scenes::{arena, at, lore};
use super::{SEED, row, speed_of, whole};

const SQUARE: (i32, i32) = (40, 40);

pub fn run(scene: &Value) -> Result<Vec<Value>, String> {
	let kind = scene["kind_of_zombie"].as_str().ok_or("a thump rate scene has a zombie kind")?;
	let reports = whole(scene, "reports")?;
	let window =
		vec![(SQUARE.0, SQUARE.1, vec![FlatObject::of_kind("window_n", ObjectKind::Window)])];
	let mut world = ZombieWorld::fighting(arena(&window), SEED);
	let crawler = kind == "crawler";
	let speed = if crawler {
		3
	} else {
		2
	};
	let zombie = world.spawn_zombie(
		&lore(speed_of(speed)?, 2, 2),
		crawler,
		at(40.5, 42.5),
		Facing::along(1.0, 0.0),
	);
	let mut noises = 0;
	for _ in 0..reports {
		let report = ThumpReport {
			zombie,
			square: SquarePos::new(SQUARE.0, SQUARE.1, 0),
			index: 1,
			thumpers: 1,
			wall_piece: false,
		};
		world.runner.resources.write::<FightReports>().ok_or("no report queue")?.post_thump(report);
		world.step();
		noises += world.sounds_waiting();
	}
	Ok(vec![row(
		"thump_rate",
		json!({"kind": kind, "object": "window", "reports": reports, "noises": noises}),
	)])
}
