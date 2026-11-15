//! The door pictures of the install (spec tile-definitions D1, world-interaction WI5 step 8): every door sprite has one other picture that
//! shows the opposite state with the same orientation, and the leaves of a double or garage door pair up the way the toggle assumes.

use pz_probe_kit::config::oracle_install;
use pz_world::fake::FlatWorld;
use pz_world::object_state::{door_sprite, other_picture};
use pz_world::tiles::TileCatalog;
use pz_world::{read_tile_table, WorldView};

const DOOR_FLAGS: [&str; 2] = ["doorN", "doorW"];

#[test]
fn every_door_sprite_of_the_install_has_its_other_picture() {
	let Ok(install) = oracle_install() else {
		eprintln!("skipped: no install");
		return;
	};
	let table = read_tile_table(&install).expect("the tile definitions");
	let names: Vec<String> = table
		.sprites
		.iter()
		.filter(|(_, sprite)| DOOR_FLAGS.iter().any(|flag| sprite.has_flag(flag)))
		.map(|(name, _)| name.clone())
		.collect();
	let world = FlatWorld::new(TileCatalog::from_definitions(table.sprites));
	let mut without = Vec::new();
	for name in &names {
		let id = world.tiles().id(name).expect("a known sprite");
		let sprite = door_sprite(&world, id);
		match other_picture(&world, &sprite) {
			Some(other) => {
				let back = door_sprite(&world, other);
				let same_orientation = DOOR_FLAGS.iter().all(|flag| {
					world.tiles().sprite(id).unwrap().has_flag(flag)
						== world.tiles().sprite(other).unwrap().has_flag(flag)
				});
				// an open leaf of a double door is drawn turned (the other orientation); every other pair keeps it
				let turns = sprite.double_leaf.is_some();
				if (!same_orientation && !turns) || other_picture(&world, &back) != Some(id) {
					without.push(format!(
						"{name}: mutual={} same_orientation={same_orientation} other={}",
						other_picture(&world, &back) == Some(id),
						world.tiles().name(other)
					));
				}
			}
			None => without.push(format!("{name}: no other picture")),
		}
	}
	eprintln!("door sprites: {}, without a proper other picture: {}", names.len(), without.len());
	assert!(names.len() > 400, "the install has about 450 door sprites");
	assert!(without.is_empty(), "{}", without.join("\n"));
}
