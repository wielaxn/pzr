//! An active zombie of the testbed attacks: it closes in, attacks from the measured range, its bite lands 33 updates later with the player unhurt (the
//! played character has no damage path yet), and its animation plays the lunge and the bite nodes of the install's data (spec `sim/zombie-catalogue.md`
//! ZC1 to ZC5 and "Oracle runs", `render/animation-state.md` AS-Z). Animation parts are skipped, with a note, with no install.

mod support;

use pz_actors::PlayerKind;
use pz_actors::body_parts::Injuries;
use pz_entities::hecs::Entity;
use pz_player::Locomotion;
use pz_zombie_testbed::PlacementRequest;
use pz_zombies::{AttackOutcome, FightEvent, FightState, HeldDown, SpeedOption};
use support::*;

const SEED: u64 = 61;
const MEASURED_RANGE: f64 = 0.683;
const BITE_DELAY_UPDATES: u64 = 33;

fn attacker_at(
	x: f64,
	y: f64,
	speed: SpeedOption,
) -> PlacementRequest {
	let mut request = PlacementRequest::new(at(x, y), west_to_east(), "Generic01");
	request.health = Some(3.0);
	request.speed = Some(speed);
	request.active = true;
	request
}

fn west_to_east() -> pz_actors::placement::Facing {
	pz_actors::placement::Facing::along(1.0, 0.0)
}

fn distance_between(
	bed: &Bed,
	zombie: Entity,
	other: Entity,
) -> f64 {
	let b = *bed.runner.world.get::<&pz_actors::placement::Position>(other).expect("a place");
	bed.position(zombie).flat_distance_to(b)
}

/// Runs until the zombie's first attack and gives its distance to the player then and the tick it began at.
fn run_to_first_attack(
	bed: &mut Bed,
	zombie: Entity,
	player: Entity,
) -> (f64, u64) {
	for _ in 0..(30 * TICKS_PER_SECOND) {
		bed.step();
		if let FightState::Attacking {
			since,
			..
		} = bed.fight(zombie)
		{
			return (distance_between(bed, zombie, player), since.0);
		}
	}
	panic!("the zombie never attacked");
}

// ZC1, ZC-RUN-1: an active zombie reaches the player and attacks from 0.683 squares; the bite lands 33 updates after the attack starts and the player's health
// and wounds do not change: the bite is an event, and the played character has no damage path yet.
#[test]
fn an_active_zombie_attacks_at_the_measured_range_and_the_bite_lands_33_updates_later() {
	let mut bed = Bed::new(SEED, None);
	let player = bed.player_at(27.5, 20.5);
	bed.runner.world.insert_one(player, Injuries::new()).expect("the player exists");
	let injuries_before = (*bed.runner.world.get::<&Injuries>(player).expect("injuries")).clone();
	let zombie = bed.place(attacker_at(20.5, 20.5, SpeedOption::FastShamblers));
	bed.take_events();
	let (range, _) = run_to_first_attack(&mut bed, zombie, player);
	assert!((range - MEASURED_RANGE).abs() < 0.02, "attack range {range}");
	// the step that found the attack ran the update the attack began at; the n-th step after it runs the update n after the start
	let mut bite_at = None;
	for step in 1..=(2 * TICKS_PER_SECOND) {
		bed.step();
		if bite_at.is_none()
			&& bed.take_events().iter().any(
				|event| matches!(event, FightEvent::BiteLanded { victim, .. } if *victim == player),
			) {
			bite_at = Some(step);
		}
	}
	let bite_at = bite_at.expect("the bite landed");
	assert_eq!(bite_at, BITE_DELAY_UPDATES);
	assert_eq!(*bed.runner.world.get::<&Injuries>(player).expect("injuries"), injuries_before);
	assert_eq!(
		*bed.runner.world.get::<&AttackOutcome>(zombie).expect("an outcome"),
		AttackOutcome::Landed
	);
}

// ZC-RUN-1: a player knocked down, getting up or lying (`Locomotion::lying_down`) is marked held down and is walked up to but not attacked.
#[test]
fn a_player_on_the_floor_is_held_down_and_not_attacked() {
	let mut bed = Bed::new(SEED, None);
	let player = bed.player_at(27.5, 20.5);
	let locomotion = Locomotion {
		lying_down: true,
		..Locomotion::default()
	};
	bed.runner.world.insert_one(player, locomotion).expect("the player exists");
	let zombie = bed.place(attacker_at(20.5, 20.5, SpeedOption::FastShamblers));
	let mut attacked = false;
	for _ in 0..(20 * TICKS_PER_SECOND) {
		bed.step();
		attacked |= matches!(bed.fight(zombie), FightState::Attacking { .. });
	}
	assert!(bed.runner.world.get::<&HeldDown>(player).is_ok(), "the player is held down");
	assert!(!attacked, "a held-down player is not attacked");
	assert!(distance_between(&bed, zombie, player) < 1.0, "the zombie walked up to it");
	bed.runner.world.get::<&mut Locomotion>(player).expect("locomotion").lying_down = false;
	bed.run_ticks(2);
	assert!(
		bed.runner.world.get::<&HeldDown>(player).is_err(),
		"the marker goes when the player stands"
	);
	assert!(bed.runner.world.get::<&PlayerKind>(player).is_ok());
}

// AS-Z: the zombie's machine goes from its walk to the lunge node and the bite's nodes: the wind-up, then the bite that lands, then back to idle.
#[test]
fn the_machine_plays_the_lunge_and_the_bite_nodes() {
	let Some(media) = media() else {
		return;
	};
	let mut bed = Bed::new(SEED, Some(&media));
	let player = bed.player_at(27.5, 20.5);
	let zombie = bed.place(attacker_at(20.5, 20.5, SpeedOption::FastShamblers));
	let mut states: Vec<String> = Vec::new();
	let mut clips_seen = std::collections::BTreeSet::new();
	for _ in 0..(14 * TICKS_PER_SECOND) {
		bed.step();
		let now = bed.action_state(zombie);
		if states.last() != Some(&now) {
			states.push(now);
		}
		clips_seen.extend(bed.clips_playing(zombie));
	}
	assert!(distance_between(&bed, zombie, player) < 1.0);
	for wanted in ["walktoward-network", "lunge-network", "attack-network"] {
		assert!(states.iter().any(|state| state == wanted), "{wanted} in {states:?}");
	}
	for clip in ["Zombie_Bite_Start", "Zombie_Bite_Success"] {
		assert!(clips_seen.contains(clip), "{clip} in {clips_seen:?}");
	}
}
