//! What a zombie is doing and wants: the component the Zombies phase reads and writes (spec `sim/client-rates.md` Z5,
//! `sim/noise-hearing.md` N6, `sim/navigation.md` N16 to N22).
//!
//! A zombie has a [`Goal`] (nothing, a spot it heard a sound at, or a target it noticed) and a [`Phase`] (what it does right now).
//! [`ZombieState`] names the phase the way the game reports a zombie's state, for the harnesses and the Lua API.

use pz_core::Tick;
use pz_entities::Handle;
use pz_nav::PathAnswer;

use crate::route::{CrossingKind, RouteTicket, WalkedRoute};

/// What the zombie wants to reach.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Goal {
	/// Nothing.
	None,
	/// The square it chose after hearing a sound.
	Spot {
		/// East-west square.
		x: i32,
		/// North-south square.
		y: i32,
		/// The level.
		level: i32,
	},
	/// A character it noticed.
	Target(Handle),
}

/// Where a crossing is in its two parts: breaking a closed window, and climbing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Crossing {
	/// What is being crossed.
	pub kind: CrossingKind,
	/// Whether the zombie is still hitting the glass (a closed window) and has not started to climb.
	pub hitting: bool,
	/// The glass health left while hitting.
	pub glass_health: i32,
	/// The tick of the next hit while hitting, or of the end of the climb.
	pub next_event_at: Tick,
}

/// What the zombie does right now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
	/// Standing still with nothing to do.
	Idle,
	/// Heard a sound: idle until `turn_at`, then the alerted turn until `walk_at`, then it walks. `asked` says the route to the spot was
	/// asked for.
	Reacting {
		/// When it leaves the idle state and begins the turn.
		turn_at: Tick,
		/// When it begins to walk.
		walk_at: Tick,
		/// Whether the route has been asked for.
		asked: bool,
	},
	/// Walking its route, or waiting for the answer to the request for one.
	Walking,
	/// Climbing through a window or over a fence, or hitting a closed window.
	Crossing(Crossing),
	/// Standing at a closed door, looking again at `recheck_at`.
	AtDoor {
		/// When it asks again.
		recheck_at: Tick,
	},
	/// No route: standing still and asking again every period. The last request was made at `asked_at`.
	NoRoute {
		/// The tick of the last request.
		asked_at: Tick,
	},
	/// Next to the target, nothing left to walk (attacks are not built yet).
	AtTarget,
}

/// A request for a route that has been made and not answered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PendingAsk {
	/// The request's name once the simulation has taken it; `None` for the instant between the zombie's decision and the hand-over.
	pub ticket: Option<RouteTicket>,
	/// Asked again at a corner while the zombie keeps walking the old route (N22).
	pub renewal: bool,
	/// The tick it was asked.
	pub asked_at: Tick,
}

/// The answer to a request, ready for the zombie to take at its next step.
#[derive(Debug, Clone, PartialEq)]
pub struct Answered {
	/// A route, no route, or already there.
	pub answer: RouteAnswer,
	/// Whether it was a renewal.
	pub renewal: bool,
	/// The tick it was asked.
	pub asked_at: Tick,
}

/// An answer in the form the zombie uses.
#[derive(Debug, Clone, PartialEq)]
pub enum RouteAnswer {
	/// A route to walk.
	Found(WalkedRoute),
	/// No route exists.
	Failed,
	/// Already on the goal's square.
	Arrived,
}

impl RouteAnswer {
	/// Reads an answer of the path finder; a found route's crossings are named through `desk`.
	pub fn from_path_answer(
		answer: &PathAnswer,
		desk: &mut dyn crate::route::RouteDesk,
	) -> RouteAnswer {
		match answer {
			PathAnswer::Found(route) => RouteAnswer::Found(WalkedRoute::from_route(route, desk)),
			PathAnswer::Failed => RouteAnswer::Failed,
			PathAnswer::Arrived => RouteAnswer::Arrived,
		}
	}
}

/// The names the game gives to what a zombie is doing (spec noise-hearing "Outputs", navigation N16 to N20).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ZombieState {
	/// Standing.
	Idle,
	/// The turn toward a sound.
	TurnAlerted,
	/// Walking straight toward something.
	WalkToward,
	/// Following a route with turns, or asking for one.
	PathFind,
	/// Hitting a closed window.
	HitWindow,
	/// Climbing through a window.
	ClimbWindow,
	/// Hopping a fence.
	ClimbFence,
}

/// The component: a zombie's goal, its phase and its route.
#[derive(Debug, Clone, PartialEq)]
pub struct Mind {
	/// What it wants to reach.
	pub goal: Goal,
	/// What it does now.
	pub phase: Phase,
	/// The route it walks.
	pub route: Option<WalkedRoute>,
	/// The request in flight.
	pub pending: Option<PendingAsk>,
	/// An answer that has come back and has not been used.
	pub answered: Option<Answered>,
}

impl Mind {
	/// A zombie standing with nothing to do.
	pub fn idle() -> Mind {
		Mind {
			goal: Goal::None,
			phase: Phase::Idle,
			route: None,
			pending: None,
			answered: None,
		}
	}

	/// Whether the zombie is free to notice a player or hear a sound: nothing to do and no goal.
	pub fn is_free(&self) -> bool {
		self.goal == Goal::None && self.phase == Phase::Idle
	}

	/// The target, if the goal is one.
	pub fn target(&self) -> Option<Handle> {
		match self.goal {
			Goal::Target(handle) => Some(handle),
			_ => None,
		}
	}

	/// What the game would call the zombie's state at tick `now`; `pathfind_ticks` is how long the path-find state lasts after a
	/// request with no route (N20).
	pub fn state(&self, now: Tick, pathfind_ticks: u64) -> ZombieState {
		match self.phase {
			Phase::Idle | Phase::AtDoor { .. } | Phase::AtTarget => ZombieState::Idle,
			Phase::Reacting {
				turn_at, walk_at, ..
			} => reaction_state(now, turn_at, walk_at, self.route.as_ref()),
			Phase::Walking => self.walking_state(),
			Phase::Crossing(crossing) => crossing_state(crossing),
			Phase::NoRoute { asked_at } => {
				if now.ticks_since(asked_at) < pathfind_ticks {
					ZombieState::PathFind
				} else {
					ZombieState::Idle
				}
			}
		}
	}

	fn walking_state(&self) -> ZombieState {
		match &self.route {
			Some(route) if route.is_straight_run() => ZombieState::WalkToward,
			_ => ZombieState::PathFind,
		}
	}
}

fn reaction_state(
	now: Tick,
	turn_at: Tick,
	walk_at: Tick,
	route: Option<&WalkedRoute>,
) -> ZombieState {
	if now < turn_at {
		ZombieState::Idle
	} else if now < walk_at {
		ZombieState::TurnAlerted
	} else if route.is_some_and(WalkedRoute::is_straight_run) {
		ZombieState::WalkToward
	} else {
		ZombieState::PathFind
	}
}

fn crossing_state(crossing: Crossing) -> ZombieState {
	match (crossing.kind, crossing.hitting) {
		(CrossingKind::ClosedWindow, true) => ZombieState::HitWindow,
		(CrossingKind::LowFence, _) => ZombieState::ClimbFence,
		_ => ZombieState::ClimbWindow,
	}
}
