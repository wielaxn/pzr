//! The four floor vertex colours of a square (`spec/render/lighting-grid.md` LG3).

use super::light::Light;
use super::surroundings::{EdgeLight, LightSurroundings};

/// Whether the squares on the two sides of an edge share the colour of a vertex: where light passes, not through a shut curtain (the wall behind a shut
/// curtain stays black beside a lit room, measured at the garage's curtained window).
// pzr:dev D721 a shut curtain does not join the squares beside it for the vertex colours (the stock leaves the wall behind it black beside a lit room); the daylight flow passes a third
fn joins(edge: EdgeLight) -> bool {
	edge == EdgeLight::Passes
}

/// The floor vertex colours of the square at (`x`, `y`): each the largest, per channel, of the light of the squares that share the corner and
/// that no wall separates from the square (`colour_at` gives a square's colour, `None` for one that is not there).
///
/// On open ground this is the plain largest of the four (888 of 888 vertices of `lg-probe1`). Inside buildings the stock leaves out the squares
/// across a wall (it reads 0 where the largest neighbour is 191 to 239, at the 38 of 900 vertices that differ); which squares count is the
/// engine's own rule, not derived. A side neighbour counts when the edge to it lets light through; the diagonal one counts when it is joined to
/// a counted side neighbour by such an edge.
// pzr:dev D154 which squares a vertex colour takes light from beside a wall follows a model fitted to the oracle's vertices, not the engine's own rule
pub fn floor_vertex_lights(
	surroundings: &dyn LightSurroundings,
	colour_at: &dyn Fn(i32, i32) -> Option<Light>,
	x: i32,
	y: i32,
) -> [Light; 4] {
	let own = colour_at(x, y).unwrap_or(Light::BLACK);
	let joined = |offset: (i32, i32)| {
		colour_at(x + offset.0, y + offset.1).filter(|_| {
			joins(surroundings.edge_between((x, y), (x + offset.0, y + offset.1)))
		})
	};
	let (north, east, south, west) = (joined((0, -1)), joined((1, 0)), joined((0, 1)), joined((-1, 0)));
	let corner = |across_x: (i32, i32), side_x: Option<Light>, across_y: (i32, i32), side_y: Option<Light>| {
		let diagonal = (across_x.0, across_y.1);
		let base = [side_x, side_y].into_iter().flatten().fold(own, Light::brightest_of);
		// pzr:opt D212 the diagonal square's edges are looked at only when its colour is brighter than the rest of the corner's, as it changes nothing otherwise (proof: `crates/plugins/runtime/light/src/logic/vertex_light.rs` test `the_quick_rule_equals_the_plain_one`)
		let diagonal_light = colour_at(x + diagonal.0, y + diagonal.1)
			.filter(|light| light.brightest_of(base) != base)
			.filter(|_| {
				let reached_from = |side: Option<Light>, offset: (i32, i32)| {
					side.is_some()
						&& joins(surroundings.edge_between((x + offset.0, y + offset.1), (x + diagonal.0, y + diagonal.1)))
				};
				reached_from(side_x, across_x) || reached_from(side_y, across_y)
			});
		diagonal_light.map_or(base, |light| light.brightest_of(base))
	};
	[
		corner((-1, 0), west, (0, -1), north),
		corner((1, 0), east, (0, -1), north),
		corner((1, 0), east, (0, 1), south),
		corner((-1, 0), west, (0, 1), south),
	]
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::logic::surroundings::EdgeLight;

	/// A 3 by 3 block with squares of given grey levels and optional walls between neighbours (`cut` lists the pairs, low square first).
	struct Block {
		levels: [[u8; 3]; 3],
		cut: Vec<((i32, i32), (i32, i32))>,
	}

	impl LightSurroundings for Block {
		fn has_square(
			&self,
			x: i32,
			y: i32,
		) -> bool {
			(0..3).contains(&x) && (0..3).contains(&y)
		}
		fn is_open_to_sky(
			&self,
			_x: i32,
			_y: i32,
		) -> bool {
			true
		}
		fn is_seen(
			&self,
			_x: i32,
			_y: i32,
		) -> bool {
			true
		}
		fn edge_between(
			&self,
			from: (i32, i32),
			to: (i32, i32),
		) -> EdgeLight {
			let (low, high) = if from <= to {
				(from, to)
			} else {
				(to, from)
			};
			if self.cut.contains(&(low, high)) {
				EdgeLight::Stopped
			} else {
				EdgeLight::Passes
			}
		}
	}

	fn vertices(
		block: &Block,
		x: i32,
		y: i32,
	) -> [u8; 4] {
		let colour = |x: i32, y: i32| {
			block.has_square(x, y).then(|| Light::grey(block.levels[y as usize][x as usize]))
		};
		floor_vertex_lights(block, &colour, x, y).map(|light| light.red)
	}

	#[test]
	fn lg3_on_open_ground_a_vertex_is_the_largest_of_the_four_squares_round_it() {
		let block = Block {
			levels: [[10, 20, 30], [40, 50, 60], [70, 80, 90]],
			cut: Vec::new(),
		};
		// the middle square: north-west corner shares 10, 20, 40, 50; north-east 20, 30, 50, 60; south-east 50, 60, 80, 90; south-west 40, 50, 70, 80.
		assert_eq!(vertices(&block, 1, 1), [50, 60, 90, 80]);
	}

	#[test]
	fn lg3_a_square_off_the_edge_of_the_world_is_left_out() {
		let block = Block {
			levels: [[10, 20, 30], [40, 50, 60], [70, 80, 90]],
			cut: Vec::new(),
		};
		assert_eq!(
			vertices(&block, 0, 0),
			[10, 20, 50, 40],
			"the north-west corner has only its own square"
		);
	}

	#[test]
	fn lg3_a_wall_keeps_the_light_beyond_it_out_of_the_vertex() {
		// A wall between the middle square and the one to its east: the north-east and south-east corners lose 60 and (60 via the east) ...
		let block = Block {
			levels: [[10, 20, 90], [40, 50, 255], [70, 80, 60]],
			cut: vec![((1, 1), (2, 1))],
		};
		let [north_west, north_east, south_east, south_west] = vertices(&block, 1, 1);
		assert_eq!(north_west, 50);
		assert_eq!(
			north_east, 90,
			"the wall hides the 255 across it; the diagonal 90 is reached round it through the square to the north"
		);
		assert_eq!(south_east, 80, "the diagonal 60 and the square below, 80");
		assert_eq!(south_west, 80);
	}

	/// The rule without the quick path: every diagonal's edges are looked at.
	fn plain_vertices(
		surroundings: &dyn LightSurroundings,
		colour_at: &dyn Fn(i32, i32) -> Option<Light>,
		x: i32,
		y: i32,
	) -> [Light; 4] {
		const CORNERS: [[(i32, i32); 3]; 4] = [
			[(-1, 0), (0, -1), (-1, -1)],
			[(1, 0), (0, -1), (1, -1)],
			[(1, 0), (0, 1), (1, 1)],
			[(-1, 0), (0, 1), (-1, 1)],
		];
		let own = colour_at(x, y).unwrap_or(Light::BLACK);
		CORNERS.map(|[across_x, across_y, diagonal]| {
			let joined = |offset: (i32, i32)| {
				colour_at(x + offset.0, y + offset.1).filter(|_| {
					joins(surroundings.edge_between((x, y), (x + offset.0, y + offset.1)))
				})
			};
			let (side_x, side_y) = (joined(across_x), joined(across_y));
			let diagonal_light = colour_at(x + diagonal.0, y + diagonal.1).filter(|_| {
				let reached_from = |side: Option<Light>, offset: (i32, i32)| {
					side.is_some()
						&& joins(surroundings.edge_between((x + offset.0, y + offset.1), (x + diagonal.0, y + diagonal.1)))
				};
				reached_from(side_x, across_x) || reached_from(side_y, across_y)
			});
			[Some(own), side_x, side_y, diagonal_light]
				.into_iter()
				.flatten()
				.fold(Light::BLACK, Light::brightest_of)
		})
	}

	/// A square block of lights with walls between some neighbours, made from a counter.
	struct Scattered {
		levels: Vec<u8>,
		stopped: Vec<bool>,
	}

	const SIDE: i32 = 9;

	impl Scattered {
		fn from_seed(mut seed: u64) -> Scattered {
			let mut next = move || {
				seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
				(seed >> 33) as u32
			};
			let steps = [0u8, 127, 170, 255, 223];
			let levels = (0..SIDE * SIDE).map(|_| steps[(next() % 5) as usize]).collect();
			let stopped = (0..SIDE * SIDE * 2).map(|_| next() % 4 == 0).collect();
			Scattered {
				levels,
				stopped,
			}
		}

		fn at(&self, x: i32, y: i32) -> Option<Light> {
			(0..SIDE).contains(&x)
				.then_some(())
				.filter(|_| (0..SIDE).contains(&y))
				.map(|_| Light::grey(self.levels[(y * SIDE + x) as usize]))
		}
	}

	impl LightSurroundings for Scattered {
		fn has_square(&self, x: i32, y: i32) -> bool {
			self.at(x, y).is_some()
		}
		fn is_open_to_sky(&self, _: i32, _: i32) -> bool {
			true
		}
		fn is_seen(&self, _: i32, _: i32) -> bool {
			true
		}
		fn edge_between(&self, from: (i32, i32), to: (i32, i32)) -> EdgeLight {
			let (near, along_x) = if to.0 != from.0 {
				(if to.0 > from.0 { from } else { to }, 0)
			} else {
				(if to.1 > from.1 { from } else { to }, 1)
			};
			let slot = ((near.1 * SIDE + near.0) * 2 + along_x) as usize;
			if self.stopped.get(slot).copied().unwrap_or(true) {
				EdgeLight::Stopped
			} else {
				EdgeLight::Passes
			}
		}
	}

	#[test]
	fn the_quick_rule_equals_the_plain_one() {
		for seed in 0..200 {
			let block = Scattered::from_seed(seed);
			let colour_at = |x: i32, y: i32| block.at(x, y);
			for y in 0..SIDE {
				for x in 0..SIDE {
					assert_eq!(
						floor_vertex_lights(&block, &colour_at, x, y),
						plain_vertices(&block, &colour_at, x, y),
						"seed {seed}, square ({x}, {y})"
					);
				}
			}
		}
	}
}
