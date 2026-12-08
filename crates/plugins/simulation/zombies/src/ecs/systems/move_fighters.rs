//! Zombies stage (fight): a zombie that lunges runs at its target, one that staggers is pushed back (client-rates Z2) and one that has begun
//! to eat shuffles toward the body for a short while (zombie-behaviour F8).

use pz_actors::placement::{Facing, Position};
use pz_entities::{In, Query, Res, Time};

use crate::ecs::fight_clock::fight_clock;
use crate::logic::fight::cycle::FightClock;
use crate::ecs::handoffs::Players;
use crate::logic::fight::motion::{eat_shuffle_step, lunge_build_up, lunge_step, stagger_step};
use crate::logic::fight::shove_slide::{HIT_REACHES_ZOMBIE_AFTER_UPDATES, Slide};
use crate::logic::fight::state::{Fight, FightState, ZombieBody};
use crate::logic::fight::tunables::FightTunables;
use crate::logic::mind::Mind;
use crate::logic::stats::ZombieStats;

/// Moves the zombies whose state moves them, one tick's step each.
pub fn move_fighters(
	players: In<Players>,
	tunables: Res<FightTunables>,
	time: Res<Time>,
	mut zombies: Query<(&mut Position, &mut Facing, &ZombieStats, &Mind, &Fight, Option<&mut ZombieBody>)>,
) {
	let clock = fight_clock(&time);
	let target_of = |mind: &Mind| {
		mind.target().and_then(|handle| players.0.iter().find(|player| player.handle == handle))
	};
	for (position, facing, stats, mind, fight, body) in zombies.iter() {
		if let Some(body) = body
			&& let Some(slide) = body.slide.as_mut()
		{
			let (moved, over) = slide_step(*position, slide, clock);
			*position = moved;
			if over {
				body.slide = None;
			}
			continue;
		}
		match fight.0 {
			FightState::Lunging {
				since,
			} => {
				if let Some(target) = target_of(mind) {
					let moving_for =
						(clock.seconds_since(since) - tunables.crowd.lunge_start_delay_s).max(0.0);
					let build_up = lunge_build_up(moving_for, tunables.crowd.lunge_ramp_s);
					let speed = tunables.lunge.speed(stats.kind) * build_up;
					let contact = tunables.lunge.contact_distance(stats.kind);
					(*position, *facing) =
						lunge_step(*position, target.position, speed, contact, clock.rate);
				}
			}
			// pzr:dev D1712 an attack that ends a lunge moves the zombie 0.19 squares toward its target in 8 updates (the stock's animation travel, fitted)
			FightState::Attacking {
				since,
				plan,
				..
			} if plan.closes_in && is_closing_in(clock.seconds_since(since), tunables.crowd.close_in_s) => {
				if let Some(target) = target_of(mind) {
					let speed = tunables.crowd.close_in_squares / tunables.crowd.close_in_s;
					(*position, *facing) =
						lunge_step(*position, target.position, speed, 0.0, clock.rate);
				}
			}
			FightState::StaggeredBack {
				away,
				after_attack,
				..
			} => {
				let speed = if after_attack {
					tunables.crowd.step_back_speed
				} else {
					tunables.stagger.speed(stats.kind)
				};
				*position = stagger_step(*position, away, speed, clock.rate);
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

/// The attack closes in on its target from the update after it began until `close_in_s` has passed.
fn is_closing_in(
	seconds_since_attack_began: f64,
	close_in_s: f64,
) -> bool {
	seconds_since_attack_began > 0.0 && seconds_since_attack_began <= close_in_s + SECONDS_SLACK
}

/// Absorbs the rounding of a count of updates divided by the update rate.
const SECONDS_SLACK: f64 = 1e-9;

/// One tick of a shove's slide: to the distance the profile has reached, along the slide's direction.
fn slide_step(
	from: Position,
	slide: &mut Slide,
	clock: FightClock,
) -> (Position, bool) {
	let ticks = clock.now.0.saturating_sub(slide.since.0);
	let updates = Slide::updates_in(ticks, clock.rate.per_second()) + HIT_REACHES_ZOMBIE_AFTER_UPDATES;
	let reached = slide.distance_at(updates);
	let moved = reached - slide.travelled;
	slide.travelled = reached;
	let position = Position {
		x: from.x + slide.direction.0 * moved,
		y: from.y + slide.direction.1 * moved,
		level: from.level,
	};
	(position, slide.is_over_at(updates))
}
