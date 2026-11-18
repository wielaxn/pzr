//! Zombies stage (fight): every zombie that has no body yet gets its health and a free fight state.

use pz_actors::SimOptions;
use pz_actors::combat::critical::ZombieToughness;
use pz_entities::hecs::{Entity, With, Without, World as Entities};
use pz_entities::{Resources, Time};
use pz_stages::{SimStage, WorldSeedNumber};

use crate::logic::fight::attack_outcome::AttackOutcome;
use crate::logic::fight::body::starting_health;
use crate::logic::fight::state::{Fight, ZombieBody};
use crate::logic::fight::streams::{FightDraw, fight_stream};
use crate::logic::fight::tunables::FightTunables;
use crate::logic::stats::ZombieStats;

/// Gives a body to every zombie without one. The health comes from the Toughness option and the zombie's own stream, so it does not
/// depend on the order the zombies are met in. A zombie is equipped in the first tick it exists in, not when it is made (the draw is
/// the same; only the moment differs).
pub fn equip_fighters(
	entities: &mut Entities,
	resources: &Resources,
) {
	let (Some(tunables), Some(time), Some(seed)) = (
		resources.read::<FightTunables>(),
		resources.read::<Time>(),
		resources.read::<WorldSeedNumber>(),
	) else {
		return;
	};
	let toughness = resources
		.read::<SimOptions>()
		.map_or(ZombieToughness::STOCK, |options| options.zombie_toughness);
	let phase_seed = seed.phase_seed(time.ticks(), SimStage::Zombies);
	let unequipped: Vec<Entity> = entities
		.query_mut::<Without<With<Entity, &ZombieStats>, &ZombieBody>>()
		.into_iter()
		.collect();
	for zombie in unequipped {
		// pzr:dev D043 a zombie's health is drawn in the first tick it exists, from its own stream, not when it is made
		let mut rng = fight_stream(phase_seed, FightDraw::Health, zombie.to_bits().get(), 0);
		let body = ZombieBody {
			health: starting_health(toughness.0, &tunables.toughness, &mut rng),
			recent_hits: 0,
			last_hit: None,
			crawler_flag: false,
		};
		let _ = entities.insert(zombie, (body, Fight::free(), AttackOutcome::Pending));
	}
}
