//! The zombie's animation on the install's data: it idles, and the fight's stagger, fall, lying, death and get-up are played by the zombie
//! action group and animation set (`render/animation-state.md` AS-Z, `render/animation-ragdoll.md` AR10). Skipped, with a note, with no install.

mod support;

use pz_zombie_testbed::PlacementRequest;
use pz_zombies::FightState;
use support::*;

const SEED: u64 = 5;
const IDLE_CLIP: &str = "Zombie_Idle";

fn placed(
	bed: &mut Bed,
	health: f32,
	attacker_at: f64,
) -> (pz_entities::hecs::Entity, pz_entities::hecs::Entity) {
	let mut request = PlacementRequest::new(at(20.5, 20.5), west(), "Generic01");
	request.health = Some(health);
	let zombie = bed.place(request);
	let attacker = bed.player_at(attacker_at, 20.5);
	bed.run_ticks(60);
	(zombie, attacker)
}

/// The action state names the zombie's machine went through, in order, for `seconds` after the hit.
fn states_after(
	bed: &mut Bed,
	zombie: pz_entities::hecs::Entity,
	seconds: u64,
) -> Vec<String> {
	let mut states: Vec<String> = Vec::new();
	for _ in 0..(seconds * TICKS_PER_SECOND) {
		bed.step();
		let now = bed.action_state(zombie);
		if states.last() != Some(&now) {
			states.push(now);
		}
	}
	states
}

// AS-Z: a zombie that stands still plays the idle clip in the idle state.
#[test]
fn an_unhit_zombie_idles() {
	let Some(media) = media() else {
		return;
	};
	let mut bed = Bed::new(SEED, Some(&media));
	let (zombie, _) = placed(&mut bed, 3.0, 19.5);
	bed.run_ticks(5 * TICKS_PER_SECOND);
	assert_eq!(bed.action_state(zombie), "idle");
	assert_eq!(bed.clips_playing(zombie), [IDLE_CLIP]);
}

// A hit from the front staggers: the machine goes to the stagger state, plays the shove stagger clip, and is back in idle once the fight's stagger
// (0.68 s) is over. A hit from behind plays another clip.
#[test]
fn a_hit_staggers_the_zombie_in_the_stagger_state_and_it_idles_again() {
	let Some(media) = media() else {
		return;
	};
	let mut bed = Bed::new(SEED, Some(&media));
	let (zombie, attacker) = placed(&mut bed, 3.0, 19.5);
	bed.post_hit(bat_hit(zombie, attacker));
	bed.run_ticks(10);
	assert_eq!(bed.action_state(zombie), "staggerback");
	assert!(
		bed.clips_playing(zombie).contains(&"Zombie_ShoveStagger_2m".to_owned()),
		"{:?}",
		bed.clips_playing(zombie)
	);
	assert_eq!(bed.variables(zombie).text("playerAttackPosition"), "FRONT");
	bed.run_ticks(3 * TICKS_PER_SECOND);
	assert_eq!(bed.action_state(zombie), "idle");
	assert_eq!(bed.clips_playing(zombie), [IDLE_CLIP]);

	let mut behind = Bed::new(SEED, Some(&media));
	let (zombie, attacker) = placed(&mut behind, 3.0, 21.5);
	behind.post_hit(bat_hit(zombie, attacker));
	behind.run_ticks(10);
	assert_eq!(behind.action_state(zombie), "staggerback");
	assert_eq!(behind.variables(zombie).text("playerAttackPosition"), "BEHIND");
	assert!(
		!behind.clips_playing(zombie).contains(&"Zombie_ShoveStagger_2m".to_owned()),
		"{:?}",
		behind.clips_playing(zombie)
	);
}

// A killing hit plays the death fall and then lies on the ground for good.
#[test]
fn a_killed_zombie_falls_and_stays_on_the_ground() {
	let Some(media) = media() else {
		return;
	};
	let mut bed = Bed::new(SEED, Some(&media));
	let (zombie, attacker) = placed(&mut bed, 0.05, 19.5);
	bed.post_hit(bat_hit(zombie, attacker));
	let states = states_after(&mut bed, zombie, 12);
	assert_eq!(states, ["idle", "falldown", "onground"]);
	assert_eq!(bed.fight(zombie), FightState::Dead);
	assert_eq!(bed.clips_playing(zombie), ["Zombie_Idle_FloorOnBack"]);
}

// A knock-down falls, lies and gets up in step with the fight: the machine is back to idle within half a second of the fight's end.
#[test]
fn a_knocked_down_zombie_falls_lies_gets_up_and_idles_with_the_fight() {
	let Some(media) = media() else {
		return;
	};
	let mut bed = Bed::new(SEED, Some(&media));
	let (zombie, attacker) = placed(&mut bed, 5.0, 19.5);
	let mut hit = bat_hit(zombie, attacker);
	hit.knocks_down = true;
	bed.post_hit(hit);
	let mut states: Vec<String> = Vec::new();
	let mut fight_free_at = None;
	let mut idle_again_at = None;
	for tick in 0..(12 * TICKS_PER_SECOND) {
		bed.step();
		let now = bed.action_state(zombie);
		if states.last() != Some(&now) {
			states.push(now.clone());
		}
		if fight_free_at.is_none() && tick > 10 && bed.fight(zombie) == FightState::Free {
			fight_free_at = Some(tick);
		}
		if idle_again_at.is_none() && tick > 10 && states.len() > 2 && now == "idle" {
			idle_again_at = Some(tick);
		}
	}
	assert_eq!(states.last().map(String::as_str), Some("idle"), "{states:?}");
	assert!(
		states.contains(&"onground".to_owned()) && states.contains(&"getup-fromOnBack".to_owned()),
		"{states:?}"
	);
	let (free, idle) =
		(fight_free_at.expect("the fight ends"), idle_again_at.expect("the machine idles"));
	assert!(
		idle.abs_diff(free) <= TICKS_PER_SECOND / 2,
		"fight free at {free}, machine idle at {idle}"
	);
}
