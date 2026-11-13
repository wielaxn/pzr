//! The light grid: the colour of every square of an area and the four floor vertex colours of each (`spec/render/lighting-grid.md`).

use super::edge_fraction::{apply_seen_fraction, seen_neighbours};
use super::flow::ground_light;
use super::light::Light;
use super::surroundings::LightSurroundings;
use super::vertex_light::floor_vertex_lights;

/// A rectangle of squares on one level: x and y from `low` up to but not including `high`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LightArea {
	pub low: (i32, i32),
	pub high: (i32, i32),
}

impl LightArea {
	pub fn new(
		low: (i32, i32),
		high: (i32, i32),
	) -> LightArea {
		LightArea {
			low,
			high,
		}
	}

	/// The area with `by` more squares on every side.
	pub fn grown(
		&self,
		by: i32,
	) -> LightArea {
		LightArea::new((self.low.0 - by, self.low.1 - by), (self.high.0 + by, self.high.1 + by))
	}

	pub fn width(&self) -> i32 {
		(self.high.0 - self.low.0).max(0)
	}

	pub fn height(&self) -> i32 {
		(self.high.1 - self.low.1).max(0)
	}

	pub fn square_count(&self) -> usize {
		self.width() as usize * self.height() as usize
	}

	pub fn contains(
		&self,
		x: i32,
		y: i32,
	) -> bool {
		(self.low.0..self.high.0).contains(&x) && (self.low.1..self.high.1).contains(&y)
	}

	/// The place of a square in a list that holds the area row by row.
	pub fn slot(
		&self,
		x: i32,
		y: i32,
	) -> Option<usize> {
		self.contains(x, y)
			.then(|| (y - self.low.1) as usize * self.width() as usize + (x - self.low.0) as usize)
	}

	/// The square of a place in such a list.
	pub fn square_at(
		&self,
		slot: usize,
	) -> (i32, i32) {
		let width = self.width() as usize;
		(self.low.0 + (slot % width) as i32, self.low.1 + (slot / width) as i32)
	}

	/// Every square of the area, row by row.
	pub fn squares(&self) -> impl Iterator<Item = (i32, i32)> + use<> {
		let area = *self;
		(area.low.1..area.high.1).flat_map(move |y| (area.low.0..area.high.0).map(move |x| (x, y)))
	}
}

/// How far light flows into a building at full strength: 16 bytes a step from 255. A grid reads this far beyond the squares it is made for, so
/// the light of a square does not depend on how much of the world is asked for.
pub const FLOW_REACH_SQUARES: i32 = 16;

/// The colours the squares of an area are lit with this picture.
#[derive(Debug, Clone)]
pub struct LightGrid {
	/// The squares the grid is made for: their floor vertices are known.
	shown: LightArea,
	/// The squares one ring beyond them, whose colours the vertices need.
	coloured: LightArea,
	squares: Vec<Option<Light>>,
	floor_vertices: Vec<Option<[Light; 4]>>,
	/// The four colours at the top of the wall of each square of `shown`, in the order of the floor vertices; none while they are the floor's.
	upper_vertices: Option<Vec<Option<[Light; 4]>>>,
}

impl LightGrid {
	/// The grid of the squares of `shown`: for each present square the ground light (the sky light on open squares, the flow into buildings
	/// that reaches [`FLOW_REACH_SQUARES`] beyond `shown`, LG2), read in full by a seen square and by the fraction of VD4 by an unseen one, then
	/// the larger of that and the sources (Li9); then the floor vertices, and the vertices at the top of the walls, which are the floor's (LG4).
	pub fn compute(
		shown: LightArea,
		surroundings: &dyn LightSurroundings,
		sky: Light,
	) -> LightGrid {
		let flow_area = shown.grown(FLOW_REACH_SQUARES);
		let ground = ground_light(flow_area, surroundings, sky);
		let coloured = shown.grown(1);
		let squares: Vec<Option<Light>> = coloured
			.squares()
			.map(|(x, y)| {
				let ground = ground[flow_area.slot(x, y).expect("the flow area holds the ring")];
				surroundings.has_square(x, y).then(|| square_light(surroundings, x, y, ground))
			})
			.collect();
		let colour_at = |x: i32, y: i32| coloured.slot(x, y).and_then(|slot| squares[slot]);
		let floor_vertices: Vec<Option<[Light; 4]>> = shown
			.squares()
			.map(|(x, y)| {
				colour_at(x, y).map(|_| floor_vertex_lights(surroundings, &colour_at, x, y))
			})
			.collect();
		LightGrid {
			shown,
			coloured,
			squares,
			floor_vertices,
			upper_vertices: None,
		}
	}

	/// The squares the grid was made for.
	pub fn area(&self) -> LightArea {
		self.shown
	}

	/// The colour of a square of the area and the ring round it; `None` for a square beyond or absent from the world.
	pub fn square_light(
		&self,
		x: i32,
		y: i32,
	) -> Option<Light> {
		self.squares[self.coloured.slot(x, y)?]
	}

	/// The four floor vertex colours of a square of the area, in the order north-west, north-east, south-east, south-west.
	pub fn floor_vertices(
		&self,
		x: i32,
		y: i32,
	) -> Option<[Light; 4]> {
		self.floor_vertices[self.shown.slot(x, y)?]
	}

	/// The four colours at the top of the wall of a square of the area, in the same order.
	pub fn upper_vertices(
		&self,
		x: i32,
		y: i32,
	) -> Option<[Light; 4]> {
		let slot = self.shown.slot(x, y)?;
		match &self.upper_vertices {
			Some(upper) => upper[slot],
			None => self.floor_vertices[slot],
		}
	}

	/// Sets the eight vertex colours of a square of the area (floor, then upper); a square the grid does not show is left alone.
	pub fn set_vertices(
		&mut self,
		x: i32,
		y: i32,
		floor: [Light; 4],
		upper: [Light; 4],
	) {
		let Some(slot) = self.shown.slot(x, y) else {
			return;
		};
		if self.floor_vertices[slot].is_some() {
			let upper_vertices = self.upper_vertices.get_or_insert_with(|| self.floor_vertices.clone());
			upper_vertices[slot] = Some(upper);
			self.floor_vertices[slot] = Some(floor);
		}
	}
}

/// The light of one present square: the ground light and the lit rooms' as far as the player has seen, and the sources.
fn square_light(
	surroundings: &dyn LightSurroundings,
	x: i32,
	y: i32,
	ground: Light,
) -> Light {
	let seen = surroundings.is_seen(x, y);
	let neighbours = if seen {
		0
	} else {
		seen_neighbours(surroundings, x, y)
	};
	let ground = ground.brightest_of(surroundings.light_of_rooms(x, y));
	apply_seen_fraction(ground, seen, neighbours).brightest_of(surroundings.light_of_sources(x, y))
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::logic::surroundings::EdgeLight;

	/// A field of open ground with the squares in `seen` seen.
	struct Field {
		seen: Vec<(i32, i32)>,
		lamp: Option<((i32, i32), Light)>,
	}

	impl LightSurroundings for Field {
		fn has_square(
			&self,
			x: i32,
			y: i32,
		) -> bool {
			(0..8).contains(&x) && (0..8).contains(&y)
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
			x: i32,
			y: i32,
		) -> bool {
			self.seen.contains(&(x, y))
		}
		fn edge_between(
			&self,
			_from: (i32, i32),
			_to: (i32, i32),
		) -> EdgeLight {
			EdgeLight::Passes
		}
		fn light_of_sources(
			&self,
			x: i32,
			y: i32,
		) -> Light {
			match self.lamp {
				Some((place, light)) if place == (x, y) => light,
				_ => Light::BLACK,
			}
		}
	}

	fn grid(
		field: &Field,
		sky: Light,
	) -> LightGrid {
		LightGrid::compute(LightArea::new((0, 0), (8, 8)), field, sky)
	}

	#[test]
	fn vd2_a_seen_open_square_has_the_sky_light_and_an_unseen_one_has_none() {
		let field = Field {
			seen: vec![(3, 3)],
			lamp: None,
		};
		let lit = grid(&field, Light::grey(184));
		assert_eq!(lit.square_light(3, 3), Some(Light::grey(184)));
		assert_eq!(lit.square_light(7, 7), Some(Light::BLACK));
	}

	#[test]
	fn vd4_the_squares_beside_the_seen_ones_read_a_fraction() {
		let field = Field {
			seen: vec![(3, 3), (4, 3), (3, 4)],
			lamp: None,
		};
		let lit = grid(&field, Light::grey(255));
		assert_eq!(lit.square_light(2, 3), Some(Light::grey(127)), "one seen neighbour");
		assert_eq!(lit.square_light(4, 4), Some(Light::grey(170)), "two seen neighbours");
		assert_eq!(lit.square_light(3, 2), Some(Light::grey(127)));
		assert_eq!(
			lit.square_light(2, 2),
			Some(Light::BLACK),
			"a diagonal neighbour does not count"
		);
	}

	#[test]
	fn li9_a_lamp_lights_an_unseen_square_and_does_not_add_to_the_ground() {
		let lamp = Light::new(200, 100, 50);
		let field = Field {
			seen: vec![(1, 1)],
			lamp: Some(((6, 6), lamp)),
		};
		let lit = grid(&field, Light::grey(120));
		assert_eq!(lit.square_light(6, 6), Some(lamp), "an unseen square takes the lamp's light");
		let on_the_ground = Field {
			seen: vec![(6, 6)],
			lamp: Some(((6, 6), lamp)),
		};
		assert_eq!(
			grid(&on_the_ground, Light::grey(120)).square_light(6, 6),
			Some(Light::new(200, 120, 120)),
			"each channel takes the larger"
		);
	}

	#[test]
	fn lg3_the_floor_vertex_of_an_edge_square_takes_the_largest_square_round_it() {
		let field = Field {
			seen: vec![(3, 3)],
			lamp: None,
		};
		let lit = grid(&field, Light::grey(200));
		// the unseen square (2, 3) next to the seen one reads 100; its north-east vertex (shared with (3, 3)) takes the seen square's 200.
		let [_, north_east, south_east, _] = lit.floor_vertices(2, 3).expect("a square");
		assert_eq!((north_east, south_east), (Light::grey(200), Light::grey(200)));
		assert_eq!(lit.floor_vertices(0, 0).expect("a square")[0], Light::BLACK);
	}

	#[test]
	fn squares_outside_the_area_or_the_world_have_no_colour() {
		let field = Field {
			seen: Vec::new(),
			lamp: None,
		};
		let lit = LightGrid::compute(LightArea::new((-2, -2), (10, 10)), &field, Light::FULL);
		assert_eq!(lit.square_light(-1, -1), None, "not in the world");
		assert_eq!(lit.square_light(20, 20), None, "outside the area");
		assert!(lit.floor_vertices(-1, 0).is_none());
	}

	#[test]
	fn the_area_lists_its_squares_row_by_row() {
		let area = LightArea::new((2, 5), (4, 7));
		assert_eq!(area.squares().collect::<Vec<_>>(), vec![(2, 5), (3, 5), (2, 6), (3, 6)]);
		assert_eq!(area.slot(3, 6), Some(3));
		assert_eq!(area.square_at(2), (2, 6));
		assert_eq!(area.slot(4, 6), None);
	}
}
