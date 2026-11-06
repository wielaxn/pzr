//! The Zombies phase's work: every zombie takes one update.
//!
//! The order of one update of the whole crowd:
//!
//! 1. The players are read once (handle and position).
//! 2. The answers to earlier requests for routes are taken from the desk and handed to their zombies.
//! 3. Every zombie takes its step ([`step_zombie`]): it reads its own components and the shared inputs and writes its own components
//!    and a small output, so the order does not matter and the step can be spread over threads. Each zombie draws from its own random
//!    stream, named by its entity and the tick.
//! 4. The requests for routes are handed to the desk, and the sounds the zombies made are returned, both in entity order.

use pz_actors::placement::{Facing, Position};
use pz_core::{Tick, TickRate, WorldRng};
use pz_entities::{Entities, Entity, EntityId, PlayerKind, With, id_to_raw};
use pz_world::{SquarePos, WorldView};

use crate::mind::{Answered, Mind, RouteAnswer};
use crate::sound::Sound;
use crate::stats::{ZombieLore, ZombieStats, draw_stats};
use crate::step::{PlayerPoint, StepEnv, StepOut, ZombieParts, step_zombie};
use crate::tunables::ZombieTunables;

/// The components a zombie is spawned with, besides its kind.
pub type ZombieBundle = (Position, Facing, ZombieStats, Mind);

/// What one run of the phase is given besides the entities.
pub struct ZombieTick<'a> {
	/// The tick being run.
	pub tick: Tick,
	/// Updates per second.
	pub rate: TickRate,
	/// The seed of this phase's random streams for this tick (one stream per zombie is derived from it).
	pub rng_seed: u64,
	/// The squares.
	pub world: &'a dyn WorldView,
	/// The sounds posted since the last run, in the order posted.
	pub sounds: &'a [Sound],
}

/// The zombie rules with their numbers.
#[derive(Debug, Clone, Default)]
pub struct ZombieSystem {
	tunables: ZombieTunables,
}

impl ZombieSystem {
	/// The rules with these numbers.
	pub fn new(tunables: ZombieTunables) -> ZombieSystem {
		ZombieSystem { tunables }
	}

	/// The numbers the rules use.
	pub fn tunables(&self) -> &ZombieTunables {
		&self.tunables
	}

	/// The components of a new zombie standing at `position`, with its stats drawn from the options.
	pub fn new_zombie(
		&self,
		lore: &ZombieLore,
		crawler: bool,
		position: Position,
		facing: Facing,
		rng: &mut WorldRng,
	) -> ZombieBundle {
		let stats = draw_stats(lore, crawler, &self.tunables.speeds, rng);
		(position, facing, stats, Mind::idle())
	}

	/// Runs one update of every zombie. Returns the sounds the zombies made, in entity order.
	pub fn update(
		&self,
		entities: &mut Entities,
		desk: &mut dyn crate::route::RouteDesk,
		input: &ZombieTick<'_>,
	) -> Vec<Sound> {
		let players = read_players(entities);
		deliver_answers(entities, desk);
		let env = StepEnv {
			tick: input.tick,
			rate: input.rate,
			tunables: &self.tunables,
			world: input.world,
			players: &players,
			sounds: input.sounds,
		};
		let outputs = step_all(entities, &env, input.rng_seed);
		hand_on(entities, desk, outputs)
	}
}

fn read_players(entities: &Entities) -> Vec<PlayerPoint> {
	let mut query = entities.query::<With<(Entity, &Position), &PlayerKind>>();
	let found: Vec<(EntityId, Position)> =
		query.iter().map(|(id, position)| (id, *position)).collect();
	found
		.into_iter()
		.filter_map(|(id, position)| {
			Some(PlayerPoint {
				handle: entities.handle_of(id).ok()?,
				position,
			})
		})
		.collect()
}

/// Hands each zombie the answer to its request, when the desk has it.
fn deliver_answers(entities: &mut Entities, desk: &mut dyn crate::route::RouteDesk) {
	for (_, mind) in entities.query_mut::<(Entity, &mut Mind)>() {
		let Some(pending) = mind.pending else {
			continue;
		};
		let Some(ticket) = pending.ticket else {
			continue;
		};
		let Some(answer) = desk.take_answer(ticket) else {
			continue;
		};
		mind.pending = None;
		mind.answered = Some(Answered {
			answer: RouteAnswer::from_path_answer(&answer, desk),
			renewal: pending.renewal,
			asked_at: pending.asked_at,
		});
	}
}

fn step_all(entities: &mut Entities, env: &StepEnv<'_>, rng_seed: u64) -> Vec<(EntityId, StepOut)> {
	let mut outputs = Vec::new();
	for (id, position, facing, stats, mind) in
		entities.query_mut::<(Entity, &mut Position, &mut Facing, &ZombieStats, &mut Mind)>()
	{
		let mut rng = WorldRng::for_stream(rng_seed, id_to_raw(id));
		let mut out = StepOut::default();
		step_zombie(
			env,
			ZombieParts {
				position,
				facing,
				stats,
				mind,
			},
			&mut rng,
			&mut out,
		);
		if out.ask.is_some() || !out.sounds.is_empty() {
			outputs.push((id, out));
		}
	}
	outputs
}

/// Gives the desk the requests, in entity order, and collects the sounds.
fn hand_on(
	entities: &mut Entities,
	desk: &mut dyn crate::route::RouteDesk,
	outputs: Vec<(EntityId, StepOut)>,
) -> Vec<Sound> {
	let mut sounds = Vec::new();
	for (id, out) in outputs {
		sounds.extend(out.sounds);
		if let Some((from, to)) = out.ask {
			submit_ask(entities, desk, id, from, to);
		}
	}
	sounds
}

fn submit_ask(
	entities: &mut Entities,
	desk: &mut dyn crate::route::RouteDesk,
	id: EntityId,
	from: SquarePos,
	to: SquarePos,
) {
	let Ok(handle) = entities.handle_of(id) else {
		return;
	};
	let ticket = desk.ask(handle, from, to);
	if let Ok(mind) = entities.get_mut::<Mind>(id) {
		match (&mut mind.pending, ticket) {
			(Some(pending), Some(ticket)) => pending.ticket = Some(ticket),
			_ => mind.pending = None,
		}
	}
}
