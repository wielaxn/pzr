//! What a landed attack of a zombie does to a character's body (spec player-danger DG1 to DG7).

use pz_core::WorldRng;

use crate::logic::body_health::danger_options::DangerOptions;
use crate::logic::body_health::new_wound::{
	Healer, WoundSetting, make_bite, make_laceration, make_scratch,
};
use crate::logic::body_parts::{BodyPart, Injuries};
use crate::logic::combat::zombie_wound::ZombieWoundKind;
use crate::logic::zombie_attack::attacked_part::{attacked_part, crawler_part};
use crate::logic::zombie_attack::defence::{BodyDefense, wound_gets_through};
use crate::logic::zombie_attack::side::AttackSide;
use crate::logic::zombie_attack::thresholds::{ThresholdInputs, wound_thresholds};
use crate::logic::zombie_attack::wound_roll::roll_wound;

/// DG4: a crawler's attack lands in one of this many.
const CRAWLER_LANDS_ONE_IN: u64 = 2;
/// DG7 (2): the immediate loss is a draw from 0 to 1 times 10 plus a whole number from 0 to this many minus one.
const IMMEDIATE_LOSS_BASE: f32 = 10.0;
const IMMEDIATE_LOSS_EXTRA_SIDES: u64 = 10;
/// DG7 (3): the Pain statistic gets this many times the part's pain weight at a landing, by kind: 18 for a scratch or a laceration, 25 for a
/// bite (measured, P1.8). Whether the burst is set or added to a Pain above 0 is not measured (`sim.danger.pain.burst.add.001`): it is added.
const CUT_PAIN_BURST: f32 = 18.0;
const BITE_PAIN_BURST: f32 = 25.0;
/// The weight the burst multiplies is the spec's pain weight PW (hand 0.50, forearm 0.60, ..., read from the bites), which is half the table's
/// weight: the Pain target takes half of the weighted sum (injury-medicine D8).
const BURST_SHARE_OF_TABLE_WEIGHT: f32 = 0.5;

/// What the chain reads about the attack and the victim.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LandingContext {
	pub side: AttackSide,
	/// The zombies on the victim, at least 1 (DG3).
	pub attackers: u32,
	/// The skill level of the weapon in the primary hand; `None` for bare hands or an item that is no weapon.
	pub weapon_level: Option<u8>,
	pub thick_skinned: bool,
	pub thin_skinned: bool,
	pub healer: Healer,
	pub zombie_inactive: bool,
	pub zombie_can_bite: bool,
	pub zombie_is_crawler: bool,
	/// The drag-down applies to this attack (DG10).
	pub drag_down: bool,
	pub options: DangerOptions,
	pub defense: BodyDefense,
}

/// What came of the landing.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum LandingOutcome {
	/// The roll did not wound, or a crawler's attack did not land.
	NoWound,
	/// The part's defence stopped the wound.
	Stopped {
		part: BodyPart,
		kind: ZombieWoundKind,
	},
	/// The wound is made on the part and took this much of its health at once; `pain_burst` is the pain the landing adds.
	Wounded {
		part: BodyPart,
		kind: ZombieWoundKind,
		health_lost: f32,
		pain_burst: f32,
	},
}

impl LandingOutcome {
	/// The zombie is told that something was wounded.
	pub fn wounded(&self) -> bool {
		matches!(self, LandingOutcome::Wounded { .. })
	}
}

fn threshold_inputs(context: &LandingContext) -> ThresholdInputs {
	ThresholdInputs {
		weapon_level: context.weapon_level,
		attackers: context.attackers,
		thick_skinned: context.thick_skinned,
		thin_skinned: context.thin_skinned,
		drag_down: context.drag_down,
		side: context.side,
		rear_vulnerability: context.options.rear_vulnerability,
		inactive_zombie: context.zombie_inactive,
	}
}

fn pain_burst_of(
	kind: ZombieWoundKind,
	part: BodyPart,
) -> f32 {
	let burst = if kind == ZombieWoundKind::Bite {
		BITE_PAIN_BURST
	} else {
		CUT_PAIN_BURST
	};
	burst * part.pain_weight() * BURST_SHARE_OF_TABLE_WEIGHT
}

/// DG7 (2): the part's health falls by a draw from 0 to 1 times 10 plus a whole number from 0 to 9, so by 0 to 19 points.
fn immediate_loss(rng: &mut WorldRng) -> f32 {
	let base = rng.unit_f64() as f32;
	base * (IMMEDIATE_LOSS_BASE + rng.below(IMMEDIATE_LOSS_EXTRA_SIDES) as f32)
}

fn make_wound(
	injuries: &mut Injuries,
	part: BodyPart,
	kind: ZombieWoundKind,
	context: &LandingContext,
	rng: &mut WorldRng,
) {
	let setting = WoundSetting {
		healer: context.healer,
		injury_severity: context.options.injury_severity,
		transmission: context.options.transmission,
		mortality: context.options.mortality,
	};
	let injury = injuries.part_mut(part);
	match kind {
		ZombieWoundKind::Scratch => make_scratch(injury, &setting, rng),
		ZombieWoundKind::Laceration => make_laceration(injury, part, &setting, rng),
		ZombieWoundKind::Bite => make_bite(injury, part, &setting, rng),
	}
}

/// DG4 to DG7: whether the attack wounds, where, with what, whether the worn defence stops it, and the wound's numbers and immediate loss.
/// A wound that gets through is made on `injuries`.
pub fn resolve_landing(
	injuries: &mut Injuries,
	context: &LandingContext,
	rng: &mut WorldRng,
) -> LandingOutcome {
	if context.zombie_is_crawler && rng.below(CRAWLER_LANDS_ONE_IN) != 0 {
		return LandingOutcome::NoWound;
	}
	let thresholds = wound_thresholds(&threshold_inputs(context));
	let Some(kind) = roll_wound(&thresholds, context.zombie_can_bite, rng) else {
		return LandingOutcome::NoWound;
	};
	let part = if context.zombie_is_crawler {
		crawler_part(rng)
	} else {
		attacked_part(context.side, context.attackers, rng)
	};
	if !wound_gets_through(context.defense.at(part).against(kind), rng.unit_f64()) {
		return LandingOutcome::Stopped {
			part,
			kind,
		};
	}
	make_wound(injuries, part, kind, context, rng);
	let health_lost = immediate_loss(rng);
	let injury = injuries.part_mut(part);
	injury.health = (injury.health - health_lost).max(0.0);
	LandingOutcome::Wounded {
		part,
		kind,
		health_lost,
		pain_burst: pain_burst_of(kind, part),
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::logic::zombie_attack::defence::Defense;

	fn context(side: AttackSide) -> LandingContext {
		LandingContext {
			side,
			attackers: 1,
			weapon_level: None,
			thick_skinned: false,
			thin_skinned: false,
			healer: Healer::Ordinary,
			zombie_inactive: false,
			zombie_can_bite: true,
			zombie_is_crawler: false,
			drag_down: false,
			options: DangerOptions::default(),
			defense: BodyDefense::naked(),
		}
	}

	/// The counts of none, scratch, laceration and bite, and the immediate losses, over `draws` landings of `context`.
	fn run(
		context: &LandingContext,
		draws: u32,
		seed: u64,
	) -> ([u32; 4], Vec<(f32, f32)>) {
		let mut rng = WorldRng::from_seed(seed);
		let mut counts = [0; 4];
		let mut losses = Vec::new();
		for _ in 0..draws {
			let mut injuries = Injuries::new();
			match resolve_landing(&mut injuries, context, &mut rng) {
				LandingOutcome::NoWound => counts[0] += 1,
				LandingOutcome::Stopped {
					..
				} => counts[0] += 1,
				LandingOutcome::Wounded {
					part,
					kind,
					health_lost,
					..
				} => {
					counts[match kind {
						ZombieWoundKind::Scratch => 1,
						ZombieWoundKind::Laceration => 2,
						ZombieWoundKind::Bite => 3,
					}] += 1;
					losses.push((
						health_lost,
						100.0 - injuries.overall_health() - part.share() * health_lost / 100.0,
					));
				}
			}
		}
		(counts, losses)
	}

	// spec DG4: from behind with no weapon every attack wounds: bite 0.39, laceration 0.42, scratch 0.19 (the old W6 mix, 8,300 calls: 0.386,
	// 0.424, 0.190).
	#[test]
	fn from_behind_every_attack_wounds_with_the_measured_mix() {
		let draws = 8_300;
		let (counts, _) = run(&context(AttackSide::Behind), draws, 21);
		assert_eq!(counts[0], 0);
		let n = f64::from(draws);
		for (count, share) in counts[1..].iter().zip([0.190, 0.424, 0.386]) {
			let sigma = (n * share * (1.0 - share)).sqrt();
			// within 5 sigma of the stock's share (the model's 0.19, 0.42 and 0.39 are inside it too)
			assert!((f64::from(*count) - n * share).abs() < 5.0 * sigma + 0.02 * n, "{counts:?}");
		}
	}

	// spec DG7 (2): the immediate loss has mean 7.25 (sd 4.50) and the body falls by exactly the part's share of it.
	#[test]
	fn the_immediate_loss_has_the_mean_of_the_model_and_the_body_follows_the_share() {
		let (_, losses) = run(&context(AttackSide::Behind), 20_000, 22);
		let mean =
			losses.iter().map(|(loss, _)| f64::from(*loss)).sum::<f64>() / losses.len() as f64;
		assert!((mean - 7.25).abs() < 5.0 * 4.50 / (losses.len() as f64).sqrt(), "{mean}");
		for (_, difference) in &losses {
			assert!(difference.abs() < 1e-3, "{difference}");
		}
	}

	// spec DG6: the part's defence for the kind is the chance the wound is stopped (a naked part: none).
	#[test]
	fn a_neck_guard_stops_everything_and_a_naked_body_nothing() {
		let guard = LandingContext {
			defense: BodyDefense::everywhere(Defense {
				bite: 100.0,
				scratch: 100.0,
			}),
			..context(AttackSide::Behind)
		};
		let (counts, losses) = run(&guard, 2_000, 23);
		assert_eq!((counts[0], losses.len()), (2_000, 0));
	}

	// spec DG4: a crawler's attack lands half the time and only on the lower body.
	#[test]
	fn a_crawler_lands_half_the_time_on_the_legs() {
		let crawler = LandingContext {
			zombie_is_crawler: true,
			..context(AttackSide::Behind)
		};
		let mut rng = WorldRng::from_seed(24);
		let mut landed = 0;
		for _ in 0..10_000 {
			if let LandingOutcome::Wounded {
				part,
				..
			} = resolve_landing(&mut Injuries::new(), &crawler, &mut rng)
			{
				assert!(part.index() >= BodyPart::Groin.index());
				landed += 1;
			}
		}
		assert!((4_700..5_300).contains(&landed), "{landed}");
	}
}
