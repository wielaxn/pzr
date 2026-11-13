//! Making one population zombie: its stats, health, look and place, and the sitting roll (spec `sim/zombie-population.md`
//! P7, P12, P13).
//!
//! [`make_zombie`] is a pure function of its inputs and a random stream and gives a [`NewZombie`]; only the plugin's apply system writes
//! to the entities.

use std::collections::BTreeSet;

use pz_actors::ZombieKind;
use pz_actors::placement::{Facing, Position};
use pz_core::WorldRng;

use super::ground::Ground;
use super::look::{SitsAgainstWall, ZombieHealth, ZombieLook};
use super::system::{PopulationEnv, Rules};
use super::tunables::PopulationTunables;
use crate::logic::mind::Mind;
use crate::logic::new_zombie::new_zombie;
use crate::logic::stats::ZombieStats;

const FULL_TURN: f64 = std::f64::consts::TAU;

/// A zombie that is about to be made: every component it starts with.
#[derive(Debug, Clone)]
pub struct NewZombie {
	position: Position,
	facing: Facing,
	stats: ZombieStats,
	mind: Mind,
	look: ZombieLook,
	health: ZombieHealth,
	sitting: SitsAgainstWall,
}

impl NewZombie {
	/// Where it will stand.
	pub fn position(&self) -> Position {
		self.position
	}

	/// Every component it starts with, to spawn it with.
	pub fn into_components(self) -> NewZombieComponents {
		(
			self.position,
			self.facing,
			self.stats,
			self.mind,
			self.look,
			self.health,
			self.sitting,
			ZombieKind,
		)
	}
}

/// The components of a population zombie, in the order [`NewZombie::into_components`] gives them.
pub type NewZombieComponents =
	(Position, Facing, ZombieStats, Mind, ZombieLook, ZombieHealth, SitsAgainstWall, ZombieKind);

/// What a zombie is made from: a place, a look and whether it sits.
#[derive(Debug, Clone)]
pub struct Made {
	/// Where it stands.
	pub position: Position,
	/// Its outfit and sex.
	pub look: ZombieLook,
	/// Whether it sits against a wall.
	pub sitting: bool,
}

/// B3: a new draw of the starting health from the toughness option (1 tough, 2 normal, 3 fragile, 4 random).
pub fn draw_health(
	toughness: u8,
	tunables: &PopulationTunables,
	rng: &mut WorldRng,
) -> f64 {
	match toughness {
		1..=3 => {
			let (base, width) = tunables.health_by_toughness[usize::from(toughness) - 1];
			base + width * rng.unit_f64()
		}
		_ => {
			let (low, high) = tunables.random_health_range;
			low + (high - low) * rng.unit_f64()
		}
	}
}

/// The middle of a square on the ground.
pub fn middle_of(square: (i32, i32)) -> Position {
	Position::middle_of_square(square.0, square.1, 0)
}

/// P7, P12: an outdoor zombie may sit against a wall. It tries with the roll chance and moves to a square beside a wall within the search
/// distance that no other zombie of its area stands on (`occupied`); with no such square it stays standing where it was.
pub fn maybe_sit_against_wall(
	position: Position,
	(ground, occupied): (&Ground<'_>, &BTreeSet<(i32, i32)>),
	tunables: &PopulationTunables,
	rng: &mut WorldRng,
) -> (Position, bool) {
	if !rng.chance(tunables.sit_roll_chance) {
		return (position, false);
	}
	let (x, y, _) = position.square();
	let mut near = ground.wall_squares_near(x, y, tunables.sit_search_squares);
	near.retain(|square| !occupied.contains(square));
	match near.len() {
		0 => (position, false),
		count => (middle_of(near[rng.below(count as u64) as usize]), true),
	}
}

/// A zombie of the population with fresh stats from the options and a fresh health.
pub fn make_zombie(
	env: &PopulationEnv<'_>,
	rules: &Rules,
	made: Made,
	rng: &mut WorldRng,
) -> NewZombie {
	let facing = Facing(rng.unit_f64() * FULL_TURN - FULL_TURN / 2.0);
	let (position, facing, stats, mind) =
		new_zombie(env.zombie_tunables, env.lore, false, made.position, facing, rng);
	NewZombie {
		position,
		facing,
		stats,
		mind,
		look: made.look,
		health: ZombieHealth(draw_health(rules.options.toughness, &rules.tunables, rng)),
		sitting: SitsAgainstWall(made.sitting),
	}
}
