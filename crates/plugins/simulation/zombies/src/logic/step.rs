//! What the rules of one zombie share: the players and sounds of the update, the request and the sounds an update hands on, and the
//! small steps several rules use (spec `sim/navigation.md` N16 to N22).
//!
//! The rules themselves are in [`answers`](super::answers), [`target`](super::target), [`perceive`](super::perceive),
//! [`plan`](super::plan), [`follow`](super::follow) and [`crossing`](super::crossing); the order they run in is the order of the systems
//! of the Zombies stage.

use pz_actors::placement::Position;
use pz_core::{Tick, TickRate};
use pz_entities::hecs::Entity;
use pz_world::{SquarePos, WorldView};

use crate::logic::mind::{Goal, Mind, PendingAsk, Phase};
use crate::logic::sight::square_of;
use crate::logic::sound::Sound;
use crate::logic::tunables::ZombieTunables;

/// A player a zombie may notice or follow.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlayerPoint {
	/// The player's handle.
	pub handle: Entity,
	/// Where the player stands.
	pub position: Position,
}

/// What every zombie reads in one update.
pub struct StepEnv<'a> {
	/// The tick being run.
	pub tick: Tick,
	/// Updates per second.
	pub rate: TickRate,
	/// The numbers of the rules.
	pub tunables: &'a ZombieTunables,
	/// The squares.
	pub world: &'a dyn WorldView,
	/// The players, in entity order.
	pub players: &'a [PlayerPoint],
	/// The sounds posted since the last update, in the order posted.
	pub sounds: &'a [Sound],
}

impl StepEnv<'_> {
	pub(crate) fn ticks(
		&self,
		seconds: f64,
	) -> u64 {
		Tick::from_seconds(seconds.max(0.0), self.rate).map_or(0, |ticks| ticks.0)
	}

	pub(crate) fn after(
		&self,
		seconds: f64,
	) -> Tick {
		Tick(self.tick.0 + self.ticks(seconds))
	}

	pub fn player(
		&self,
		handle: Entity,
	) -> Option<&PlayerPoint> {
		self.players.iter().find(|player| player.handle == handle)
	}
}

/// What an update hands on to the simulation.
#[derive(Debug, Default)]
pub struct StepOut {
	/// A route the zombie wants: from the first square to the second.
	pub ask: Option<(SquarePos, SquarePos)>,
	/// Sounds the zombie made.
	pub sounds: Vec<Sound>,
}

pub fn become_idle(mind: &mut Mind) {
	mind.goal = Goal::None;
	mind.phase = Phase::Idle;
	mind.route = None;
}

/// Records the request; the simulation hands the route back a few updates later.
pub fn ask_for_route(
	env: &StepEnv<'_>,
	position: Position,
	mind: &mut Mind,
	renewal: bool,
	out: &mut StepOut,
) {
	let Some(goal) = goal_square(env, mind.goal) else {
		become_idle(mind);
		return;
	};
	out.ask = Some((square_of(position), goal));
	mind.pending = Some(PendingAsk {
		ticket: None,
		renewal,
		asked_at: env.tick,
	});
}

fn goal_square(
	env: &StepEnv<'_>,
	goal: Goal,
) -> Option<SquarePos> {
	match goal {
		Goal::None => None,
		Goal::Spot {
			x,
			y,
			level,
		} => Some(SquarePos::new(x, y, level)),
		Goal::Target(handle) => env.player(handle).map(|player| square_of(player.position)),
	}
}

pub fn finish_route(mind: &mut Mind) {
	match mind.goal {
		Goal::Target(_) => {
			mind.route = None;
			mind.phase = Phase::AtTarget;
		}
		_ => become_idle(mind),
	}
}
