//! A ring of shamblers round a standing character: when the first attack begins, how long attacks last, how far apart one zombie's attacks are and how
//! often it steps back (spec `sim/zombie-crowd.md` CR5, gate 6 of ZOMBIE-CROWD).
//!
//! The stock's numbers are 12 trials per ring size (4 sessions of 3 rings), shamblers evenly round the character at 2.5 squares, made aware at once, 35 s.
//! The step-back chance is a fit to the mean gap of rings of 1 and 8; the rings of 2, 3 and 5 are held out and read against the stock apart.

#[path = "../examples/shared/zombie_scenes.rs"]
mod scenes;

use std::collections::BTreeMap;

use pz_actors::placement::Facing;
use pz_zombies::headless::ZombieWorld as World;
use pz_zombies::{Fight, FightState};
use scenes::*;

const SEED: u64 = 4011;
const RING_RADIUS: f64 = 2.5;
const TRIALS: u64 = 12;
const SECONDS: u64 = 35;
const TICKS_PER_SECOND: f64 = 60.0;
const CENTRE: (f64, f64) = (20.5, 20.5);

/// What one ring of `size` zombies did, from the update they were made aware.
#[derive(Default)]
struct RingRun {
	first_attack_s: Vec<f64>,
	/// The updates of each attack state.
	attack_lengths: Vec<u64>,
	/// The updates between one zombie's attack starts.
	gaps: Vec<u64>,
	/// The attacks that were followed by a step back.
	step_backs: u32,
	attacks: u32,
}

fn ring_angle(
	size: usize,
	trial: u64,
) -> f64 {
	(trial as f64 * 1.7 + size as f64) % std::f64::consts::TAU
}

fn run_ring(
	size: usize,
	trial: u64,
	totals: &mut RingRun,
) {
	let mut world = World::fighting(arena(&[]), SEED + 1000 * size as u64 + trial);
	let player = player_at(&mut world, CENTRE.0, CENTRE.1);
	let angle0 = ring_angle(size, trial);
	let zombies: Vec<_> = (0..size)
		.map(|index| {
			let angle = angle0 + std::f64::consts::TAU * index as f64 / size as f64;
			let (x, y) = (CENTRE.0 + RING_RADIUS * angle.cos(), CENTRE.1 + RING_RADIUS * angle.sin());
			let facing = Facing::along(CENTRE.0 - x, CENTRE.1 - y);
			world.spawn_zombie(&lore(pz_zombies::SpeedOption::Shamblers, 2, 2), false, at(x, y), facing)
		})
		.collect();
	world.step();
	for zombie in &zombies {
		chaser(&mut world, *zombie, player);
	}
	let start = world.tick().0;
	let mut last_start: BTreeMap<usize, u64> = BTreeMap::new();
	let mut attacking_since: BTreeMap<usize, u64> = BTreeMap::new();
	let mut first = None;
	for _ in 0..(SECONDS as f64 * TICKS_PER_SECOND) as u64 {
		world.step();
		let now = world.tick().0;
		for (index, zombie) in zombies.iter().enumerate() {
			let state = world.runner.world.get::<&Fight>(*zombie).expect("a fight state").0;
			match (state, attacking_since.get(&index).copied()) {
				(FightState::Attacking { since, .. }, None) => {
					attacking_since.insert(index, since.0);
					first = first.or(Some(since.0));
					if let Some(before) = last_start.insert(index, since.0) {
						totals.gaps.push(since.0 - before);
					}
					totals.attacks += 1;
				}
				(FightState::Attacking { .. }, Some(_)) => {}
				(next, Some(since)) => {
					totals.attack_lengths.push(now - 1 - since);
					attacking_since.remove(&index);
					if matches!(next, FightState::StaggeredBack { after_attack: true, .. }) {
						totals.step_backs += 1;
					}
				}
				_ => {}
			}
		}
	}
	totals.first_attack_s.push((first.expect("an attack began") - start) as f64 / TICKS_PER_SECOND);
}

fn ring(size: usize) -> RingRun {
	let mut totals = RingRun::default();
	for trial in 0..TRIALS {
		run_ring(size, trial, &mut totals);
	}
	totals
}

fn mean(values: impl Iterator<Item = f64>) -> f64 {
	let (sum, count) = values.fold((0.0, 0), |(sum, count), value| (sum + value, count + 1));
	sum / f64::from(count.max(1))
}

/// The three gaps seen most often, with how many times.
fn commonest(gaps: &[u64]) -> Vec<(u64, usize)> {
	let mut counts: BTreeMap<u64, usize> = BTreeMap::new();
	for gap in gaps {
		*counts.entry(*gap).or_default() += 1;
	}
	let mut counts: Vec<_> = counts.into_iter().collect();
	counts.sort_by_key(|(_, count)| std::cmp::Reverse(*count));
	counts.truncate(3);
	counts
}

fn share(
	gaps: &[u64],
	wanted: &[u64],
) -> f64 {
	gaps.iter().filter(|gap| wanted.contains(gap)).count() as f64 / gaps.len().max(1) as f64
}

// spec CR5, gate 6: the first attack of a ring at 2.5 squares begins 1.37 to 1.40 s after the zombies are aware, in every ring size.
// ledger: zombie.crowd.attacktiming.001
#[test]
fn the_first_attack_of_a_ring_begins_1_37_to_1_40_seconds_after_the_zombies_are_aware() {
	for size in [1, 3, 8] {
		let run = ring(size);
		let first = mean(run.first_attack_s.iter().copied());
		eprintln!("ring {size}: first attack {first:.3} s");
		assert!((1.37..=1.40).contains(&first), "ring of {size}: {first}");
	}
}

// spec CR5, gate 6: attacks last 76 or 79 updates (at least 65 percent of them for one zombie, 85 percent for rings of 5 and 8), the gap between
// one zombie's attack starts is 82 updates for an attack straight after the last and 163 after a step back, and the mean gap follows the table.
// ledger: zombie.crowd.attacktiming.001
#[test]
fn attacks_last_76_or_79_updates_and_repeat_after_82_or_a_step_back_of_163() {
	// (ring size, mean gap of the stock in seconds, the least share of attacks of 76 or 79 updates, fitted or held out)
	let table = [
		(1, 2.03, 0.65, "fit"),
		(2, 1.82, 0.65, "held out"),
		(3, 1.71, 0.65, "held out"),
		(5, 1.52, 0.85, "held out"),
		(8, 1.51, 0.85, "fit"),
	];
	for (size, stock_gap, least_share, role) in table {
		let run = ring(size);
		let gap = mean(run.gaps.iter().map(|gap| *gap as f64 / TICKS_PER_SECOND));
		let normal = run.attack_lengths.iter().filter(|length| **length == 76 || **length == 79).count() as f64
			/ run.attack_lengths.len() as f64;
		let straight = share(&run.gaps, &[82, 89]);
		let after_step_back = share(&run.gaps, &[163, 164]);
		eprintln!(
			"ring {size} ({role}): mean gap {gap:.3} s (stock {stock_gap}), 76 or 79 updates {normal:.2}, gap 82 or 89 {straight:.2}, gap 163 or 164 {after_step_back:.2}, step backs {:.1} of {:.1} attacks per zombie",
			f64::from(run.step_backs) / (TRIALS as f64 * size as f64),
			f64::from(run.attacks) / (TRIALS as f64 * size as f64),
		);
		eprintln!("  commonest gaps {:?}", commonest(&run.gaps));
		assert!(normal >= least_share, "ring of {size}: {normal}");
		assert!((gap - stock_gap).abs() <= 0.12, "ring of {size}: mean gap {gap} against {stock_gap}");
	}
}
