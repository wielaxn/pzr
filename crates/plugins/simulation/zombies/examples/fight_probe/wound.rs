//! F6: the wound a landed attack makes. A victim is attacked once per tick on each body part in turn; after every landing the part is read
//! and then healed, so each row is a wound on a clean part.

use pz_actors::body_parts::{BodyPart, Injuries, PartInjury};
use pz_actors::combat::zombie_wound::ZombieWoundKind;
use pz_actors::placement::Facing;
use pz_zombies::headless::ZombieWorld;
use pz_zombies::{Defense, FightEvent, FightEvents, FightReports, LandingReport};
use serde_json::{Value, json};

use super::scenes::{arena, at, lore, player_at};
use super::{SEED, row, whole};

pub fn run(scene: &Value) -> Result<Vec<Value>, String> {
	let landings = whole(scene, "landings_per_part")?;
	let mut world = ZombieWorld::fighting(arena(&[]), SEED);
	let zombie = world.spawn_zombie(
		&lore(pz_zombies::SpeedOption::Shamblers, 2, 2),
		false,
		at(30.5, 30.5),
		Facing::along(-1.0, 0.0),
	);
	let victim = player_at(&mut world, 29.5, 30.5);
	world.runner.world.insert_one(victim, Injuries::new()).map_err(|e| format!("{e:?}"))?;
	world.step();
	let mut rows = Vec::new();
	for part in BodyPart::ALL {
		for _ in 0..landings {
			let report = LandingReport {
				zombie,
				victim,
				part,
				defense: Defense::default(),
			};
			world
				.runner
				.resources
				.write::<FightReports>()
				.ok_or("no report queue")?
				.post_landing(report);
			world.step();
			let events =
				world.runner.resources.write::<FightEvents>().ok_or("no events")?.take_all();
			let Some(kind) = events.iter().find_map(made_kind) else {
				continue;
			};
			let mut injuries =
				world.runner.world.get::<&mut Injuries>(victim).map_err(|e| format!("{e:?}"))?;
			let hurt = *injuries.part(part);
			*injuries.part_mut(part) = PartInjury::default();
			rows.push(row(
				"wound",
				json!({"part": part.name(), "wound": kind_name(kind), "bleeding_time": hurt.bleeding_time, "infected": hurt.infected}),
			));
		}
	}
	Ok(rows)
}

fn made_kind(event: &FightEvent) -> Option<ZombieWoundKind> {
	match event {
		FightEvent::WoundMade {
			kind,
			..
		} => Some(*kind),
		_ => None,
	}
}

fn kind_name(kind: ZombieWoundKind) -> &'static str {
	match kind {
		ZombieWoundKind::Scratch => "scratched",
		ZombieWoundKind::Laceration => "cut",
		ZombieWoundKind::Bite => "bitten",
	}
}
