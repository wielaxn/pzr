//! The components a zombie is spawned with.

use pz_actors::placement::{Facing, Position};
use pz_core::WorldRng;

use super::mind::Mind;
use super::stats::{ZombieLore, ZombieStats, draw_stats};
use super::tunables::ZombieTunables;

/// The components a zombie is spawned with: where it stands, which way it faces, what it is like, what it is doing.
pub type ZombieBundle = (Position, Facing, ZombieStats, Mind);

/// The components of a new zombie standing at `position`, with its stats drawn from the options.
pub fn new_zombie(
	tunables: &ZombieTunables,
	lore: &ZombieLore,
	crawler: bool,
	position: Position,
	facing: Facing,
	rng: &mut WorldRng,
) -> ZombieBundle {
	let stats = draw_stats(lore, crawler, &tunables.speeds, rng);
	(position, facing, stats, Mind::idle())
}
