//! The values the systems of the Zombies stage hand to each other within one tick (ecs.md 17.2). Each is made by one system and
//! read by the systems after it; none survives the tick.

use std::collections::BTreeSet;

use pz_actors::HitReport;
use pz_actors::placement::{Facing, Position};
use pz_entities::Handoff;
use pz_entities::hecs::Entity;
use pz_world::SquarePos;
use pz_world::view::ChunkPos;

use crate::ecs::resources::fight_reports::ThumpReport;
use crate::logic::mind::{Answered, Phase};
use crate::logic::perceive::HeardSound;
use crate::logic::population::{Changes, ZombieSnapshot};
use crate::logic::sound::Sound;
use crate::logic::step::PlayerPoint;

macro_rules! list_handoff {
	($(#[$doc:meta])* $name:ident, $item:ty) => {
		$(#[$doc])*
		#[derive(Debug, Default)]
		pub struct $name(pub Vec<$item>);

		impl Handoff for $name {
			fn clear(&mut self) {
				self.0.clear();
			}
		}
	};
}

list_handoff!(
	/// The players zombies may notice and follow, in entity order.
	Players,
	PlayerPoint
);

list_handoff!(
	/// The sounds posted since the zombies last listened, in the order posted.
	Sounds,
	Sound
);

list_handoff!(
	/// The answers to earlier requests for routes that are due this tick, with the zombie each belongs to.
	RouteAnswers,
	(Entity, Answered)
);

list_handoff!(
	/// The free zombies that noticed a player this tick: the zombie and the player.
	SightNotices,
	(Entity, Entity)
);

list_handoff!(
	/// The free zombies that heard a sound this tick and did not notice a player, with what each does about it.
	HearingResponses,
	(Entity, HeardSound)
);

/// A change of what a zombie wants to reach, decided from what it noticed and heard.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GoalChange {
	/// It follows the player it noticed.
	Notice(Entity),
	/// It reacts to the sound it heard.
	Hear(HeardSound),
}

list_handoff!(
	/// The goal changes of this tick, one per zombie at most.
	GoalChanges,
	(Entity, GoalChange)
);

/// What a zombie does in this tick, from what it is doing when its turn comes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Action {
	/// What it is doing.
	pub phase: Phase,
	/// Whether it walks or crosses along a route it has (the follow rule), or only decides about asking (the plan rule).
	pub follows_route: bool,
}

list_handoff!(
	/// The zombies that act in this tick, in entity order; an idle zombie does nothing and is not listed.
	Actions,
	(Entity, Action)
);

/// A request for a route: who asks, from which square to which, and the place of the asking zombie in [`Actions`] (requests are
/// handed to the path service in that order).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RouteRequest {
	/// The place in the list of actions.
	pub order: usize,
	/// The zombie that asks.
	pub zombie: Entity,
	/// The square it stands on.
	pub from: SquarePos,
	/// The square it wants to reach.
	pub to: SquarePos,
}

list_handoff!(
	/// The routes zombies ask for without walking: after a turn, with no route, at a door, beside a target that moved.
	PlannedRequests,
	RouteRequest
);

/// Where a zombie stands and faces after walking.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Move {
	/// The zombie.
	pub zombie: Entity,
	/// Its new place.
	pub position: Position,
	/// Its new facing.
	pub facing: Facing,
}

/// What the zombies that walk or cross hand on: where they got to, the routes they ask for on the way, and the sounds they made.
#[derive(Debug, Default)]
pub struct FollowOutcome {
	/// The new places of the zombies that moved or turned.
	pub moves: Vec<Move>,
	/// The routes asked for at corners and ends of crossings.
	pub requests: Vec<RouteRequest>,
	/// The sounds made, in entity order.
	pub sounds: Vec<Sound>,
}

impl Handoff for FollowOutcome {
	fn clear(&mut self) {
		self.moves.clear();
		self.requests.clear();
		self.sounds.clear();
	}
}

/// The chunks the players load this tick.
#[derive(Debug, Default)]
pub struct LoadedChunks(pub BTreeSet<ChunkPos>);

impl Handoff for LoadedChunks {
	fn clear(&mut self) {
		self.0.clear();
	}
}

list_handoff!(
	/// The zombies standing outside the loaded chunks, as the population rules see them.
	OutsideZombies,
	ZombieSnapshot
);

/// What the population asks for this tick: zombies to remove and zombies to make.
#[derive(Debug, Default)]
pub struct PopulationChanges(pub Changes);

impl Handoff for PopulationChanges {
	fn clear(&mut self) {
		self.0 = Changes::default();
	}
}

list_handoff!(
	/// The weapon hits on zombies that the clients reported since the fight last looked, in the order posted.
	ReportedHits,
	HitReport
);

list_handoff!(
	/// The bites that landed on a victim this tick: the zombie and the victim, in the order they landed.
	LandedBites,
	(Entity, Entity)
);

list_handoff!(
	/// The thumps on doors and windows that the clients reported, in the order posted.
	ReportedThumps,
	ThumpReport
);
