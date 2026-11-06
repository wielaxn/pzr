//! The zombie intensity noise mask (spec map-files.md Z3): with the sandbox setting `ZombieVoronoiNoise` on, the
//! stored intensity of each chunk is kept or set to 0 by seeded cell noise. The mask is exact, a function of the
//! world seed text, the chunk's position and the layer table, so a world made from the same seed text has the same
//! zombie-free areas as in the original.

use std::collections::HashMap;

use pz_core::rng::SeedRandom;
use pz_core::seed::text_seed_number;
use pz_data_maps::grid::{CELL_CHUNKS, CellPos};

/// Z3c: the multipliers that mix a unit square's position into its point hash, and the multiplier and shift that
/// scramble it.
const X_MIXER: i64 = 1619;
const Y_MIXER: i64 = 31337;
const SCRAMBLE_MULTIPLIER: i64 = 60493;
const SCRAMBLE_SHIFT: u32 = 13;
/// Z3c: the unit squares around a position, each way.
const SQUARES_AROUND: i64 = 1;
/// Z3a: the most points per unit square taken from a layer table (a guard against absurd tables).
const MOST_POINTS: u32 = 1024;
/// The largest position (in unit squares) a layer is asked about; beyond it, or for a scale that makes the
/// position not a finite number, the layer gives no value (doubles stay exact far below it).
const LARGEST_POSITION: f64 = 1.0e15;

/// Z3a: which distance a layer reports.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClosestRule {
	First,
	Second,
	SecondMinusFirst,
}

/// Z3a: one layer of the layer table.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NoiseLayer {
	pub points: u32,
	pub closest: ClosestRule,
	pub scale: f64,
	pub cutoff: f64,
}

impl NoiseLayer {
	/// Z3a: the values a layer takes for keys its table entry leaves out.
	pub const DEFAULTS: NoiseLayer = NoiseLayer {
		points: 1,
		closest: ClosestRule::SecondMinusFirst,
		scale: 16.0,
		cutoff: 0.2,
	};
}

/// Z3a: the stock layer table, two layers (data file `zombie_voronoi`).
pub const STOCK_LAYERS: [NoiseLayer; 2] = [
	NoiseLayer {
		points: 1,
		closest: ClosestRule::SecondMinusFirst,
		scale: 12.0,
		cutoff: 0.15,
	},
	NoiseLayer {
		points: 1,
		closest: ClosestRule::SecondMinusFirst,
		scale: 55.0,
		cutoff: 0.08,
	},
];

/// Z3c: the signed 32-bit number that seeds the points of the unit square (a, b) of a layer with 64-bit number `s`.
fn square_hash(layer_number: i64, a: i64, b: i64) -> i32 {
	let mut h = layer_number ^ X_MIXER.wrapping_mul(a);
	h ^= Y_MIXER.wrapping_mul(b);
	h = h
		.wrapping_mul(h)
		.wrapping_mul(h)
		.wrapping_mul(SCRAMBLE_MULTIPLIER);
	((h >> SCRAMBLE_SHIFT) ^ h) as i32
}

/// One layer with its seed number and the points of the unit squares drawn so far (each square's points are
/// drawn once and kept).
#[derive(Debug, Clone)]
struct SeededLayer {
	layer: NoiseLayer,
	number: i64,
	squares: HashMap<(i64, i64), Vec<(f64, f64)>>,
}

impl SeededLayer {
	/// Z3c: the points of a unit square: two `nextDouble` values per point, the point being (a + d1, b + d2).
	fn points_of_square(&mut self, a: i64, b: i64) -> &[(f64, f64)] {
		let (number, count) = (self.number, self.layer.points.min(MOST_POINTS));
		self.squares.entry((a, b)).or_insert_with(|| {
			let mut random = SeedRandom::from_seed(i64::from(square_hash(number, a, b)));
			(0..count)
				.map(|_| {
					let (d1, d2) = (random.next_unit(), random.next_unit());
					(a as f64 + d1, b as f64 + d2)
				})
				.collect()
		})
	}

	/// Z3c: the layer's value at (u, v): from the squared distances to the points of the nine unit squares around,
	/// sorted ascending. `None` when the layer has too few points to give the value.
	fn value(&mut self, u: f64, v: f64) -> Option<f64> {
		if !(u.abs() < LARGEST_POSITION && v.abs() < LARGEST_POSITION) {
			return None;
		}
		let (floor_u, floor_v) = (u.floor() as i64, v.floor() as i64);
		let mut distances = Vec::new();
		for a in floor_u - SQUARES_AROUND..=floor_u + SQUARES_AROUND {
			for b in floor_v - SQUARES_AROUND..=floor_v + SQUARES_AROUND {
				distances.extend(
					self.points_of_square(a, b)
						.iter()
						.map(|&(px, py)| (u - px) * (u - px) + (v - py) * (v - py)),
				);
			}
		}
		distances.sort_by(f64::total_cmp);
		match self.layer.closest {
			ClosestRule::First => distances.first().copied(),
			ClosestRule::Second => distances.get(1).copied(),
			ClosestRule::SecondMinusFirst => Some(*distances.get(1)? - *distances.first()?),
		}
	}

	/// Z3d: the chunk (world chunk numbers) is cut when the value is below the cutoff. A layer without a value cuts
	/// nothing.
	fn cuts(&mut self, chunk_x: i64, chunk_y: i64) -> bool {
		let scale = self.layer.scale;
		let cutoff = self.layer.cutoff;
		self.value(chunk_x as f64 / scale, chunk_y as f64 / scale)
			.is_some_and(|value| value < cutoff)
	}
}

/// The noise mask of a world: one seeded layer per entry of the layer table.
#[derive(Debug, Clone)]
pub struct IntensityNoise {
	layers: Vec<SeededLayer>,
}

impl IntensityNoise {
	/// Z3b: layer i uses the 64-bit number `hash(seed text) + i`.
	pub fn new(seed_text: &str, table: &[NoiseLayer]) -> IntensityNoise {
		let base = text_seed_number(seed_text);
		IntensityNoise {
			layers: table
				.iter()
				.zip(0i64..)
				.map(|(&layer, i)| SeededLayer {
					layer,
					number: base + i,
					squares: HashMap::new(),
				})
				.collect(),
		}
	}

	/// The mask of the stock layer table.
	pub fn stock(seed_text: &str) -> IntensityNoise {
		IntensityNoise::new(seed_text, &STOCK_LAYERS)
	}

	/// Z3d: a chunk (world chunk numbers) is cut when any layer cuts it.
	pub fn chunk_is_cut(&mut self, chunk_x: i64, chunk_y: i64) -> bool {
		let mut any_cut = false;
		for layer in &mut self.layers {
			any_cut |= layer.cuts(chunk_x, chunk_y);
		}
		any_cut
	}

	/// Z3: the value a chunk of a cell reads at world start from its stored value: unchanged, or 0 when cut.
	pub fn masked_intensity(&mut self, stored: u8, cell: CellPos, (lx, ly): (i32, i32)) -> u8 {
		if stored == 0 {
			return 0;
		}
		let chunk_x = i64::from(cell.0) * i64::from(CELL_CHUNKS) + i64::from(lx);
		let chunk_y = i64::from(cell.1) * i64::from(CELL_CHUNKS) + i64::from(ly);
		if self.chunk_is_cut(chunk_x, chunk_y) {
			0
		} else {
			stored
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn the_point_hash_of_a_square_follows_the_documented_mixing() {
		// Expected values from the reference reader tools/oracle/pzmap_noise.py point_hash(seed, a, b).
		assert_eq!(square_hash(111_528, 3, 4), 1_117_969_999);
		assert_eq!(square_hash(111_529, -2, 7), -80_814_820);
	}

	#[test]
	fn a_chunk_is_cut_by_the_stock_layers_the_way_the_reference_says() {
		// Expected cut flags from tools/oracle/pzmap_noise.py layers_for('pzr') for 12 chunks.
		let mut noise = IntensityNoise::stock("pzr");
		let chunks = [
			(0, 0),
			(100, 100),
			(1300, 1000),
			(1700, 590),
			(2900, 1500),
			(-5, -9),
		];
		let cut: Vec<bool> = chunks
			.iter()
			.map(|&(x, y)| noise.chunk_is_cut(x, y))
			.collect();
		assert_eq!(cut, [false, false, true, true, true, true]);
	}

	#[test]
	fn zero_stays_zero_and_a_cut_chunk_reads_zero() {
		let mut noise = IntensityNoise::stock("pzr");
		assert_eq!(noise.masked_intensity(0, (3, 4), (5, 6)), 0);
		let (mut kept, mut cut) = (0, 0);
		for ly in 0..CELL_CHUNKS {
			for lx in 0..CELL_CHUNKS {
				match noise.masked_intensity(7, (40, 37), (lx, ly)) {
					0 => cut += 1,
					7 => kept += 1,
					other => panic!("a stored 7 became {other}"),
				}
			}
		}
		assert_eq!(kept + cut, 1024);
		assert!(
			cut > 0 && kept > 0,
			"a stock cell has both kinds: kept {kept}, cut {cut}"
		);
	}

	#[test]
	fn the_same_seed_text_gives_the_same_mask_and_another_text_another_one() {
		let sample = |text: &str| {
			let mut noise = IntensityNoise::stock(text);
			(0..400)
				.map(|n| noise.chunk_is_cut(n * 7 % 997, n * 13 % 991))
				.collect::<Vec<_>>()
		};
		assert_eq!(sample("alpha"), sample("alpha"));
		assert_ne!(sample("alpha"), sample("beta"));
	}

	#[test]
	fn the_closest_rules_and_odd_tables_give_values_without_a_panic() {
		let layer = |points, closest| NoiseLayer {
			points,
			closest,
			scale: 4.0,
			cutoff: 0.5,
		};
		for rule in [
			ClosestRule::First,
			ClosestRule::Second,
			ClosestRule::SecondMinusFirst,
		] {
			let mut noise = IntensityNoise::new("x", &[layer(2, rule)]);
			let _ = noise.chunk_is_cut(10, -10);
		}
		let mut none = IntensityNoise::new("x", &[layer(0, ClosestRule::SecondMinusFirst)]);
		assert!(
			!none.chunk_is_cut(1, 1),
			"a layer with no points cuts nothing"
		);
		let mut flat = IntensityNoise::new(
			"x",
			&[NoiseLayer {
				scale: 0.0,
				..layer(1, ClosestRule::First)
			}],
		);
		let _ = flat.chunk_is_cut(5, 5);
		let mut empty = IntensityNoise::new("", &[]);
		assert!(!empty.chunk_is_cut(i64::MAX, i64::MIN));
		let mut huge = IntensityNoise::new("x", &[layer(u32::MAX, ClosestRule::First)]);
		let _ = huge.chunk_is_cut(0, 0);
	}
}
