//! The clothes a simulated zombie wears: what the renderer draws and what armours the melee hits (spec `data/clothing-outfits.md` O3 to O9,
//! `sim/weapon-melee.md` WM8a).

use crate::logic::combat::zombie_armour::{Armour, ArmourLayer, CreationHoles};
use crate::logic::looks::dressing::scripts::ClothingScripts;
use crate::logic::looks::dressing::worn::WornItems;
use pz_core::rng::WorldRng;

/// The garments of a zombie, drawn once when it is made. The simulation owns the draw: the renderer reads `worn` for what it draws and the swing reads
/// `armour` for what a hit is multiplied by, so what is drawn is what armours the hit.
#[derive(Debug, Clone, PartialEq)]
pub struct ZombieClothes {
	/// The garments in the order they were put on, each with its own look.
	pub worn: WornItems,
	/// The garments' defense at each part, after the holes the zombie got when it was made.
	pub armour: Armour,
}

impl ZombieClothes {
	/// The clothes of a zombie made in these garments: each garment's defense from its script, then the holes of a fresh zombie (WM8a).
	pub fn made(
		worn: WornItems,
		scripts: &ClothingScripts,
		rng: &mut WorldRng,
	) -> ZombieClothes {
		let layers = worn
			.items
			.iter()
			.map(|garment| {
				scripts
					.cover_of_type(&garment.item_type)
					.map_or_else(ArmourLayer::bare, ArmourLayer::of)
			})
			.collect();
		let armour = Armour::of_layers(layers).with_creation_holes(CreationHoles::NEW_WORLD, rng);
		ZombieClothes {
			worn,
			armour,
		}
	}
}
