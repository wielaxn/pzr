//! The four floor vertex colours of a square (`spec/render/lighting-grid.md` LG3).

use super::light::Light;
use super::surroundings::LightSurroundings;

/// For each corner of a square, in the order north-west, north-east, south-east, south-west, the offsets of the neighbour across the vertical
/// line through the corner, of the one across the horizontal line, and of the diagonal one: the three squares that share the corner with it.
const CORNER_NEIGHBOURS: [[(i32, i32); 3]; 4] = [
	[(-1, 0), (0, -1), (-1, -1)],
	[(1, 0), (0, -1), (1, -1)],
	[(1, 0), (0, 1), (1, 1)],
	[(-1, 0), (0, 1), (-1, 1)],
];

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
	CORNER_NEIGHBOURS.map(|[across_x, across_y, diagonal]| {
		let joined = |offset: (i32, i32)| {
			colour_at(x + offset.0, y + offset.1).filter(|_| {
				surroundings.edge_between((x, y), (x + offset.0, y + offset.1)).lets_light_through()
			})
		};
		let side_x = joined(across_x);
		let side_y = joined(across_y);
		let diagonal_light = colour_at(x + diagonal.0, y + diagonal.1).filter(|_| {
			let reached_from = |side: Option<Light>, offset: (i32, i32)| {
				side.is_some()
					&& surroundings
						.edge_between(
							(x + offset.0, y + offset.1),
							(x + diagonal.0, y + diagonal.1),
						)
						.lets_light_through()
			};
			reached_from(side_x, across_x) || reached_from(side_y, across_y)
		});
		[Some(own), side_x, side_y, diagonal_light]
			.into_iter()
			.flatten()
			.fold(Light::BLACK, Light::brightest_of)
	})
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
}
