//! Zombies stage (fight): a zombie that lunges runs at its target, one that staggers is pushed back (client-rates Z2) and one that has begun
//! to eat shuffles toward the body for a short while (zombie-behaviour F8).

use pz_actors::placement::{Facing, Position};
use pz_entities::{In, Query, Res, Time};

use crate::ecs::fight_clock::fight_clock;
use crate::ecs::handoffs::Players;
use crate::logic::fight::motion::{eat_shuffle_step, lunge_step, stagger_step};
use crate::logic::fight::state::{Fight, FightState};
use crate::logic::fight::tunables::FightTunables;
use crate::logic::mind::Mind;
use crate::logic::stats::ZombieStats;

/// Moves the zombies whose state moves them, one tick's step each.
pub fn move_fighters(
	players: In<Players>,
	tunables: Res<FightTunables>,
	time: Res<Time>,
	mut zombies: Query<(&mut Position, &mut Facing, &ZombieStats, &Mind, &Fight)>,
) {
	let clock = fight_clock(&time);
	let target_of = |mind: &Mind| {
		mind.target().and_then(|handle| players.0.iter().find(|player| player.handle == handle))
	};
	for (position, facing, stats, mind, fight) in zombies.iter() {
		match fight.0 {
			FightState::Lunging => {
				if let Some(target) = target_of(mind) {
					let speed = tunables.lunge.speed(stats.kind);
					let contact = tunables.lunge.contact_distance(stats.kind);
					(*position, *facing) =
						lunge_step(*position, target.position, speed, contact, clock.rate);
				}
			}
			FightState::StaggeredBack {
				away,
				..
			} => {
				*position =
					stagger_step(*position, away, tunables.stagger.speed(stats.kind), clock.rate);
			}
			FightState::Eating {
				since,
			} if clock.now < clock.after_tick(since, tunables.eat.shuffle_s) => {
				if let Some(body) = target_of(mind) {
					let (speed, nearest) = (tunables.eat.shuffle_speed, tunables.eat.nearest);
					*position =
						eat_shuffle_step(*position, body.position, speed, nearest, clock.rate);
				}
			}
			_ => {}
		}
	}
}
