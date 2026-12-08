//! What dresses a zombie: the install's appearance files and the tables the game's Lua built (spec `data/clothing-outfits.md` O3 to O9). The simulation
//! draws each zombie's garments once with it; the renderer reads the same files to draw what was drawn.

use std::sync::Arc;

use pz_core::rng::WorldRng;

use crate::ecs::components::zombie_clothes::ZombieClothes;
use crate::logic::looks::dressing::defaults::DefaultClothing;
use crate::logic::looks::dressing::locations::BodyLocations;
use crate::logic::looks::dressing::pinned::PinnedGarment;
use crate::logic::looks::dressing::{DressSettings, Dresser};
use crate::logic::looks::install_world::AppearanceWorld;

/// The inputs of dressing, shared by the simulation and the renderer. A game without it makes zombies with no clothes.
#[derive(Clone)]
pub struct ZombieDressing {
	appearance: Arc<AppearanceWorld>,
	locations: Arc<BodyLocations>,
	defaults: Arc<DefaultClothing>,
}

impl ZombieDressing {
	/// The dressing over the install's appearance files, the body locations of the `Human` group and the default clothing the Lua built.
	pub fn new(
		appearance: Arc<AppearanceWorld>,
		locations: BodyLocations,
		defaults: DefaultClothing,
	) -> ZombieDressing {
		ZombieDressing {
			appearance,
			locations: Arc::new(locations),
			defaults: Arc::new(defaults),
		}
	}

	/// The install's appearance files and item scripts.
	pub fn appearance(&self) -> &Arc<AppearanceWorld> {
		&self.appearance
	}

	/// The body locations of the `Human` group.
	pub fn locations(&self) -> &BodyLocations {
		&self.locations
	}

	/// The default clothing of the Lua's table.
	pub fn defaults(&self) -> &DefaultClothing {
		&self.defaults
	}

	fn dresser(&self) -> Dresser<'_> {
		Dresser {
			data: &self.appearance.data,
			scripts: &self.appearance.scripts,
			locations: &self.locations,
			defaults: &self.defaults,
			settings: DressSettings::default(),
		}
	}

	/// A zombie of the outfit, its garments drawn and its creation holes made (an outfit the install does not have gives a naked zombie).
	pub fn dress_outfit(
		&self,
		outfit: &str,
		female: bool,
		rng: &mut WorldRng,
	) -> ZombieClothes {
		let worn = self.dresser().dress(outfit, female, rng);
		ZombieClothes::made(worn, &self.appearance.scripts, rng)
	}

	/// A zombie in the garments a tester pinned, in place of the outfit's draws; the holes are made as for any zombie.
	pub fn dress_pinned(
		&self,
		garments: &[PinnedGarment],
		rng: &mut WorldRng,
	) -> Result<ZombieClothes, String> {
		let worn = self.dresser().dress_pinned(garments, rng)?;
		Ok(ZombieClothes::made(worn, &self.appearance.scripts, rng))
	}
}
