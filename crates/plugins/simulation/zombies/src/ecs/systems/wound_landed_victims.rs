//! Zombies stage (fight): a bite that landed on a character with a body wounds it, or the worn clothes stop it (spec player-danger DG1 to
//! DG7, injury-medicine W1 to W4, clothing H2).

use pz_actors::body_health::body_state::BodyHealth;
use pz_actors::body_health::danger_options::DangerOptions;
use pz_actors::body_health::new_wound::Healer;
use pz_actors::body_parts::Injuries;
use pz_actors::ecs::calls::combat::Fighter;
use pz_actors::ecs::calls::danger::{weapon_level_in_hand, worn_body_defense};
use pz_actors::extra_stats::ExtraStats;
use pz_actors::{GodMode, ZombieClothes};
use pz_actors::moodles::Moodles;
use pz_actors::placement::{Facing, Position};
use pz_actors::zombie_attack::after_landing::{LandedBody, apply_landing_aftermath};
use pz_actors::zombie_attack::bite_mask::can_bite_wearing;
use pz_actors::zombie_attack::defence::BodyDefense;
use pz_actors::zombie_attack::landing::{LandingContext, LandingOutcome, resolve_landing};
use pz_actors::zombie_attack::side::AttackSide;
use pz_actors::{
	BiteTaken, BitesTaken, Inventory, ItemStore, KnownTraits, SimOptions, Skills, UpdatePacing,
};
use pz_entities::hecs::Entity;
use pz_entities::{In, Query, Res, ResMut, Time};
use pz_stages::{SimStage, WorldSeedNumber};

use crate::ecs::handoffs::LandedBites;
use crate::ecs::resources::fight_reports::{FightEvent, FightEvents};
use crate::logic::fight::state::{Fight, FightState};
use crate::logic::fight::streams::{FightDraw, fight_stream};
use crate::logic::mind::Mind;
use crate::logic::stats::{SpeedKind, ZombieStats};

/// DG3: a zombie counts as an attacker of the victim within this squared distance.
const ATTACKER_DISTANCE_SQUARED: f64 = 0.81;
/// The identifiers of the traits that change the wound roll.
const THICK_SKINNED: &str = "base:thickskinned";
const THIN_SKINNED: &str = "base:thinskinned";

/// One zombie as the count of attackers sees it.
type ZombieRow<'a> = (Entity, &'a Position, &'a ZombieStats, &'a Mind, &'a Fight);

/// DG3: the zombies that target the victim, stand within 0.9 squares, are no crawlers and attack or lunge; at least the one that landed.
fn attackers_of(
	victim: Entity,
	victim_position: &Position,
	zombies: &[ZombieRow<'_>],
) -> u32 {
	let counted = zombies
		.iter()
		.filter(|(_, position, stats, mind, fight)| {
			let (dx, dy) = (position.x - victim_position.x, position.y - victim_position.y);
			mind.target() == Some(victim)
				&& stats.kind != SpeedKind::Crawler
				&& matches!(fight.0, FightState::Attacking { .. } | FightState::Lunging { .. })
				&& dx * dx + dy * dy < ATTACKER_DISTANCE_SQUARED
		})
		.count() as u32;
	counted.max(1)
}

/// Rolls the chain of each bite that landed on a character with a body, makes the wound the clothes did not stop, runs the extra body
/// update that follows a landing and reports the result.
pub fn wound_landed_victims(
	landings: In<LandedBites>,
	(time, seed, pacing): (Res<Time>, Res<WorldSeedNumber>, Option<Res<UpdatePacing>>),
	options: Option<Res<SimOptions>>,
	items: Option<Res<ItemStore>>,
	(mut events, mut bites): (ResMut<FightEvents>, ResMut<BitesTaken>),
	mut zombies: Query<(Entity, &Position, &ZombieStats, &Mind, &Fight)>,
	(mut clothes, mut gods): (Query<&ZombieClothes>, Query<&GodMode>),
	mut victims: Query<(
		&Position,
		Option<&Facing>,
		&mut Injuries,
		&mut BodyHealth,
		&mut Moodles,
		&mut ExtraStats,
		Option<&Skills>,
		Option<&Inventory>,
		Option<&KnownTraits>,
	)>,
) {
	let phase_seed = seed.phase_seed(time.ticks(), SimStage::Zombies);
	let danger = options.map_or_else(DangerOptions::default, |options| options.danger);
	let multiplier = pacing.map_or(1.0, |pacing| pacing.raw());
	let mut zombies = zombies.view();
	let rows: Vec<ZombieRow<'_>> = zombies.iter_mut().collect();
	let mut victims = victims.view();
	let gods = gods.view();
	let clothes = clothes.view();
	for (order, &(zombie, victim)) in landings.0.iter().enumerate() {
		let Some((position, facing, injuries, body, moodles, extra, skills, inventory, traits)) =
			victims.get_mut(victim)
		else {
			continue;
		};
		// A dead victim is not attacked again: its body is eaten (zombie-behaviour F8).
		if body.death.dead {
			continue;
		}
		let Some((zombie_position, stats)) =
			rows.iter().find(|row| row.0 == zombie).map(|row| (*row.1, row.2))
		else {
			continue;
		};
		let from_crawler = stats.kind == SpeedKind::Crawler;
		let side = facing.map_or(AttackSide::Front, |facing| {
			AttackSide::of_attacker(*position, *facing, zombie_position)
		});
		// pzr:ext D1709 a character in god mode takes the bite's reaction and no wound (the stock's god mode, set in a debug game only)
		if gods.get(victim).is_some() {
			bites.push(BiteTaken {
				victim,
				zombie,
				side,
				from_crawler,
				wounded: false,
			});
			events.push(FightEvent::BiteHarmless {
				zombie,
				victim,
			});
			continue;
		}
		let worn = match (items.as_deref(), inventory) {
			(Some(items), Some(inventory)) => worn_body_defense(items, *inventory),
			_ => BodyDefense::naked(),
		};
		let weapon_level = match (items.as_deref(), skills, inventory) {
			(Some(items), Some(skills), Some(inventory)) => weapon_level_in_hand(
				items,
				&Fighter {
					skills,
					moodles,
					inventory: *inventory,
				},
			),
			_ => None,
		};
		// pzr:dev D1706 a zombie is never inactive and only the masks measured in P1.11 stop its bite: the inactive phase (+20 on the three thresholds) of player-danger DG4 is not built
		let context = LandingContext {
			side,
			attackers: attackers_of(victim, position, &rows),
			weapon_level,
			thick_skinned: traits.is_some_and(|known| known.has(THICK_SKINNED)),
			thin_skinned: traits.is_some_and(|known| known.has(THIN_SKINNED)),
			healer: traits.map_or(Healer::Ordinary, Healer::of_traits),
			zombie_inactive: false,
			zombie_can_bite: clothes.get(zombie).is_none_or(|clothes| can_bite_wearing(&clothes.worn)),
			zombie_is_crawler: from_crawler,
			drag_down: false,
			options: danger,
			defense: worn,
		};
		let mut rng =
			fight_stream(phase_seed, FightDraw::WoundKind, zombie.to_bits().get(), order as u64);
		let outcome = resolve_landing(injuries, &context, &mut rng);
		if let LandingOutcome::Wounded {
			pain_burst,
			..
		} = outcome
		{
			apply_landing_aftermath(
				LandedBody {
					injuries,
					body,
					moodles,
					extra,
					multiplier,
					wound_infection_factor: danger.wound_infection_factor,
				},
				pain_burst,
				&mut rng,
			);
		}
		if outcome.wounded() {
			body.death.attacked_by = Some(zombie);
		}
		bites.push(BiteTaken {
			victim,
			zombie,
			side,
			from_crawler,
			wounded: outcome.wounded(),
		});
		events.push(match outcome {
			LandingOutcome::Wounded {
				part,
				kind,
				..
			} => FightEvent::WoundMade {
				victim,
				part,
				kind,
			},
			LandingOutcome::Stopped {
				part,
				kind,
			} => FightEvent::WoundStopped {
				victim,
				part,
				kind,
			},
			LandingOutcome::NoWound => FightEvent::BiteHarmless {
				zombie,
				victim,
			},
		});
	}
}
