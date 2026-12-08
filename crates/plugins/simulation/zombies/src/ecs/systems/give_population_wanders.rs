//! Zombies stage: a zombie of the population that does not sit against a wall wanders when it has nothing to do (ZC21).

use pz_entities::Resources;
use pz_entities::hecs::{Entity, World};

use crate::logic::inert::Inert;
use crate::logic::population::SitsAgainstWall;
use crate::logic::wanderer::Wanderer;

/// Gives the wander marker to every population zombie that stands (a sitting one stays where it sits) and has not got it.
// pzr:dev D1710 every standing population zombie wanders, indoor ones too; the original's idle zombies wander except indoor ones, and the population does not keep which zombies were made indoors
pub fn give_population_wanders(
	world: &mut World,
	_resources: &Resources,
) {
	let standing: Vec<Entity> = world
		.query::<(Entity, &SitsAgainstWall)>()
		.without::<&Wanderer>()
		.without::<&Inert>()
		.iter()
		.filter(|(_, sitting)| !sitting.0)
		.map(|(entity, _)| entity)
		.collect();
	for zombie in standing {
		let _ = world.insert_one(zombie, Wanderer::default());
	}
}
