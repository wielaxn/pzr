//! Building a world for the renderer: the one place `pz-render-shared` calls the world builder, so the harness and the client
//! (which may not depend on `pz-world`) get a [`WorldMap`] from an install.

use std::fmt;
use std::path::Path;

use pz_world::types::Entities;
use pz_world::edit::WorldEdit;
use pz_world::{
	ErosionSetup, ObjectKind, SquarePos, WorldBuilder, WorldMap, WorldRecipe, WorldSeed, WorldView,
};

/// Why the world could not be opened.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorldOpenError(pub String);

impl fmt::Display for WorldOpenError {
	fn fmt(
		&self,
		f: &mut fmt::Formatter<'_>,
	) -> fmt::Result {
		f.write_str(&self.0)
	}
}

impl std::error::Error for WorldOpenError {}

/// The world of an install for a seed, started as `erosion` says. No chunk is made yet; the caller loads the area it draws.
pub fn open_world(
	install: &Path,
	erosion: &ErosionSetup,
	seed: WorldSeed,
) -> Result<WorldMap, WorldOpenError> {
	let mut recipe = WorldRecipe::new(install, erosion.clone());
	recipe.seed = seed;
	open_recipe(recipe)
}

/// The world a recipe describes.
pub fn open_recipe(recipe: WorldRecipe) -> Result<WorldMap, WorldOpenError> {
	WorldBuilder::build(recipe).map_err(|error| WorldOpenError(error.message))
}

/// The rule a player standing at a square runs on the world (spec cutaway.md C31): above ground with no floor and no room, over a room that
/// has not been fixed, the roof level above the room gets its floors. Returns how many squares got a floor, `None` when nothing triggered.
/// The offscreen scene's player runs it before the picture, as the stock's teleported player does.
pub fn add_roof_floors_over_player(
	world: &mut WorldMap,
	square: (i32, i32, i32),
) -> Option<usize> {
	let player = SquarePos::new(square.0, square.1, square.2);
	pz_world::roof_floors::add_roof_floors(world, &mut Entities::new(), player)
		.map(|plan| plan.floors)
}

/// A curtain whose picture was changed: where it is and the picture it showed before.
pub type ChangedCurtain = ((i32, i32, i32), String);

/// Draws the curtains a golden run found drawn shut (a world starts with some curtains shut and the map holds every curtain open): the curtains
/// changed before are shown as they were, then at each listed square the curtain object takes the shut picture named, which makes it shut for sight
/// and light too. A square whose curtain already shows that picture, or that has none, is left alone. `changed` holds what this call changed, to
/// give back to the next call; the number of curtains changed is returned.
pub fn draw_curtains_shut(
	world: &mut WorldMap,
	curtains: &[((i32, i32, i32), String)],
	changed: &mut Vec<ChangedCurtain>,
) -> usize {
	for (place, picture) in std::mem::take(changed) {
		show_curtain(world, place, &picture);
	}
	for (place, picture) in curtains {
		if let Some(before) = show_curtain(world, *place, picture) {
			changed.push((*place, before));
		}
	}
	changed.len()
}

/// Gives the curtain object of a square the picture named; the picture it showed, `None` when it has none or shows that one already.
fn show_curtain(
	world: &mut WorldMap,
	(x, y, z): (i32, i32, i32),
	picture: &str,
) -> Option<String> {
	let pos = SquarePos::new(x, y, z);
	let sprite = world.tiles().id(picture)?;
	let (index, before) = {
		let square = world.square(pos)?;
		let (index, curtain) = square
			.objects()
			.enumerate()
			.find(|(_, o)| o.kind() == ObjectKind::Curtain && o.sprite() != sprite)?;
		(index, world.tiles().name(curtain.sprite()).to_owned())
	};
	let edit = WorldEdit::ReplaceSprite {
		pos,
		index,
		sprite,
	};
	world.editor(&mut Entities::new()).apply(&edit).ok()?;
	Some(before)
}
