//! The zombie intensity of chunks, as the population reads it (spec `spec/data/map-files.md` Z1 to Z3).
//!
//! A chunk's intensity is the value stored in its cell's header, kept or set to 0 by the seeded cell noise when the sandbox option
//! `ZombieVoronoiNoise` is on. [`ZombieIntensity`] is what the population asks; [`IntensityMask`] is the noise with its option;
//! [`MapIntensity`] reads a built [`WorldMap`] through a mask.

use std::collections::BTreeMap;
use std::sync::Mutex;

use pz_data_maps::grid::chunk_in_cell;
pub use pz_data_maps::grid::{CELL_CHUNKS, CHUNK_SQUARES, cell_of_chunk};
use pz_data_maps::{MetaGrid, chunk_intensity};

use crate::WorldMap;
use crate::intensity_noise::IntensityNoise;
use crate::view::ChunkPos;

/// Where the zombie intensity of a chunk comes from.
pub trait ZombieIntensity {
	/// The intensity of a chunk, 0 to 10: 0 means no outdoor zombie lives there with the default distribution.
	fn zombie_intensity(
		&self,
		chunk: ChunkPos,
	) -> u8;
}

/// The intensity of a fixed set of chunks, read once from another source so that the population can own it (a chunk not in the table
/// reads 0).
#[derive(Debug, Clone, Default)]
pub struct IntensityTable(BTreeMap<ChunkPos, u8>);

impl IntensityTable {
	/// Reads the intensity of `chunks` from `source`.
	pub fn read(
		source: &dyn ZombieIntensity,
		chunks: impl IntoIterator<Item = ChunkPos>,
	) -> IntensityTable {
		IntensityTable(
			chunks.into_iter().map(|chunk| (chunk, source.zombie_intensity(chunk))).collect(),
		)
	}
}

impl ZombieIntensity for IntensityTable {
	fn zombie_intensity(
		&self,
		chunk: ChunkPos,
	) -> u8 {
		self.0.get(&chunk).copied().unwrap_or(0)
	}
}

/// The zombie-free noise of a world seed, with the option that switches it.
#[derive(Debug)]
pub struct IntensityMask {
	noise: Option<Mutex<IntensityNoise>>,
}

impl IntensityMask {
	/// The mask of a seed text; `enabled` is the sandbox option `ZombieVoronoiNoise`.
	pub fn new(
		seed_text: &str,
		enabled: bool,
	) -> IntensityMask {
		IntensityMask {
			noise: enabled.then(|| Mutex::new(IntensityNoise::stock(seed_text))),
		}
	}

	/// The value a chunk reads: its stored value, or 0 when the noise cuts it.
	pub fn read(
		&self,
		grid: &MetaGrid,
		chunk: ChunkPos,
	) -> u8 {
		let cell = (cell_of_chunk(chunk.0), cell_of_chunk(chunk.1));
		let local = chunk_in_cell(chunk);
		debug_assert!((0..CELL_CHUNKS).contains(&local.0) && (0..CELL_CHUNKS).contains(&local.1));
		let stored = chunk_intensity(grid, cell, local);
		match &self.noise {
			Some(noise) => noise
				.lock()
				.expect("the noise mask is never held across a panic")
				.masked_intensity(stored, cell, local),
			None => stored,
		}
	}
}

/// A built world's intensity through a mask.
pub struct MapIntensity<'a> {
	world: &'a WorldMap,
	mask: &'a IntensityMask,
}

impl<'a> MapIntensity<'a> {
	/// Reads `world` through `mask`.
	pub fn new(
		world: &'a WorldMap,
		mask: &'a IntensityMask,
	) -> MapIntensity<'a> {
		MapIntensity {
			world,
			mask,
		}
	}
}

impl ZombieIntensity for MapIntensity<'_> {
	fn zombie_intensity(
		&self,
		chunk: ChunkPos,
	) -> u8 {
		self.mask.read(self.world.meta_grid(), chunk)
	}
}
