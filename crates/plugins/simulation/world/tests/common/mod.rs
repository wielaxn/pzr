//! Helpers the basement tests share: the install, the worlds, and the oracle run E51 (`map_basements`, seed `pzr`).

#![allow(dead_code)]

use std::path::PathBuf;

use pz_core::WorldSeed;
use pz_probe_kit::config::{oracle_install, repo_root};
use pz_world::{
	BasementSource, ErosionSetup, SquareArea, SquarePos, WorldBuilder, WorldMap, WorldRecipe,
	WorldView,
};

/// The oracle run E51 (spec map-extras B6 to B8): seed `pzr`, the stock map with its basements placed.
pub const E51_RUN: &str = "20261104T035616Z-d8d6c8";
const GOLDEN_FOLDER: &str = ".local/golden/map_basements";

pub fn install() -> Option<PathBuf> {
	match oracle_install() {
		Ok(install) => Some(install),
		Err(reason) => {
			eprintln!("skipped: the install is not available ({reason})");
			None
		}
	}
}

/// The folder of the E51 run, when it is on this machine.
pub fn e51_folder() -> Option<PathBuf> {
	let folder = repo_root().join(GOLDEN_FOLDER).join(E51_RUN);
	if folder.join("snapshots.jsonl").is_file() {
		Some(folder)
	} else {
		eprintln!("skipped: the oracle run {E51_RUN} is not on this machine");
		None
	}
}

/// Erosion switched off (no draw table), so that a world holds what the map files and the stamps give, as the E51 dump does.
pub fn erosion_off() -> ErosionSetup {
	let mut setup = ErosionSetup::default_in(&repo_root());
	setup.draw_table = PathBuf::from("/nonexistent/draw-table.bin");
	setup
}

pub fn world(
	install: PathBuf,
	erosion: ErosionSetup,
	seed: &str,
	basements: BasementSource,
) -> WorldMap {
	let mut recipe = WorldRecipe::new(install, erosion);
	recipe.seed = WorldSeed::new(seed);
	recipe.basements = basements;
	WorldBuilder::build(recipe).expect("the world builds")
}

/// The squares of an area as lists of sprite names per object (shown sprite first, then attached), on every level.
pub fn lists(
	world: &WorldMap,
	area: SquareArea,
) -> Vec<(SquarePos, Vec<Vec<String>>)> {
	let mut out = Vec::new();
	for chunk in world.loaded_chunks() {
		for z in chunk.levels() {
			for square in chunk.squares(z) {
				let at = square.pos();
				if area.contains(at.x, at.y) {
					let objects = square
						.objects()
						.map(|o| {
							std::iter::once(o.sprite())
								.chain(o.attached().iter().copied())
								.map(|id| world.tiles().name(id).to_owned())
								.collect()
						})
						.collect();
					out.push((at, objects));
				}
			}
		}
	}
	out
}
