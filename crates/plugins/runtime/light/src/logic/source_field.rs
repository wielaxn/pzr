//! The light every source of an area gives each square, with the line of sight between source and square (`spec/render/lighting-sources.md`
//! LT1, `lighting.md` Li9, Li15: light does not pass a wall).

use super::light::Light;
use super::source::LightSource;
use super::surroundings::{EdgeLight, LightSurroundings};
use super::grid::LightArea;

/// Whether light goes from one square to another: along the straight line between them, every edge between neighbouring squares lets it
/// through; a step across a corner needs both ways round it open.
pub fn line_is_clear(
	surroundings: &dyn LightSurroundings,
	from: (i32, i32),
	to: (i32, i32),
) -> bool {
	let (across, down) = ((to.0 - from.0).abs(), (to.1 - from.1).abs());
	let steps = across.max(down);
	let mut at = from;
	for step in 1..=steps {
		let next = (
			from.0 + round_div((to.0 - from.0) * step, steps),
			from.1 + round_div((to.1 - from.1) * step, steps),
		);
		if !step_is_clear(surroundings, at, next) {
			return false;
		}
		at = next;
	}
	true
}

/// The integer quotient rounded to the nearest, halves away from zero.
fn round_div(
	numerator: i32,
	denominator: i32,
) -> i32 {
	if denominator == 0 {
		return 0;
	}
	let twice = 2 * numerator + denominator * numerator.signum();
	twice / (2 * denominator)
}

fn step_is_clear(
	surroundings: &dyn LightSurroundings,
	from: (i32, i32),
	to: (i32, i32),
) -> bool {
	if !surroundings.has_square(to.0, to.1) {
		return false;
	}
	let (dx, dy) = (to.0 - from.0, to.1 - from.1);
	if dx == 0 || dy == 0 {
		return crosses(surroundings.edge_between(from, to));
	}
	let via_x = (from.0 + dx, from.1);
	let via_y = (from.0, from.1 + dy);
	[via_x, via_y].iter().all(|&corner| {
		surroundings.has_square(corner.0, corner.1)
			&& crosses(surroundings.edge_between(from, corner))
			&& crosses(surroundings.edge_between(corner, to))
	})
}

/// Whether the light of a source crosses an edge: where sight passes, and not through a shut curtain, which only lets the daylight through (a third of
/// it, Li19).
// pzr:dev D721 a lamp's or a lit room's light does not cross a shut curtain (the stock lights nothing behind a shut curtain; measured at the garage's curtained window) where the daylight passes a third
fn crosses(edge: EdgeLight) -> bool {
	edge == EdgeLight::Passes
}

/// The light a lit room gives the squares of `area`: `colour` on each of its squares, and outside it the colour falls off linearly over `reach`
/// squares from the nearest square of the room that has a clear line to it.
// pzr:dev D211 the light outside a lit room is the octagon fall-off over 7 squares from the room's edge squares along a clear line, fitted to the stock's squares, not its own rule
pub fn light_of_room(
	area: LightArea,
	room_squares: &[(i32, i32)],
	colour: Light,
	reach: i32,
	surroundings: &dyn LightSurroundings,
) -> Vec<Light> {
	let mut field = vec![Light::BLACK; area.square_count()];
	let mut inside = vec![false; area.square_count()];
	for &(x, y) in room_squares {
		if let Some(slot) = area.slot(x, y) {
			field[slot] = colour;
			inside[slot] = true;
		}
	}
	let is_inside = |x: i32, y: i32| area.slot(x, y).is_some_and(|slot| inside[slot]);
	for &(x, y) in room_squares {
		// a square deep inside the room has a nearer square of the room towards every square outside
		let on_the_edge = SIDE_STEPS.iter().any(|&(dx, dy)| !is_inside(x + dx, y + dy));
		if on_the_edge {
			let source = LightSource::of_light((x, y), colour, reach);
			splat_outside(&mut field, area, &source, &inside, surroundings);
		}
	}
	field
}

/// The four steps to a side neighbour.
const SIDE_STEPS: [(i32, i32); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];

fn splat_outside(
	field: &mut [Light],
	area: LightArea,
	source: &LightSource,
	inside: &[bool],
	surroundings: &dyn LightSurroundings,
) {
	let reach = source.held_radius();
	let round_corners = distances_round_corners(source, surroundings);
	for y in source.place.1 - reach..=source.place.1 + reach {
		for x in source.place.0 - reach..=source.place.0 + reach {
			let Some(slot) = area.slot(x, y) else {
				continue;
			};
			if inside[slot] || !surroundings.has_square(x, y) {
				continue;
			}
			if !could_add_light(source, field[slot], (x, y)) {
				continue;
			}
			if let Some(light) = light_reaching(source, &round_corners, surroundings, (x, y)) {
				field[slot] = field[slot].brightest_of(light);
			}
		}
	}
}

/// Whether the source could give the square more than it has: no way to it is shorter than the octagon distance, so a source that does not beat
/// the square's light at that distance gives nothing.
fn could_add_light(
	source: &LightSource,
	has: Light,
	square: (i32, i32),
) -> bool {
	source.light_at(square).brightest_of(has) != has
}

/// The light the source gives a square it reaches: by the straight line when that is clear (the octagon distance), else by the way round the corners
/// of the walls.
fn light_reaching(
	source: &LightSource,
	round_corners: &TravelledDistances,
	surroundings: &dyn LightSurroundings,
	square: (i32, i32),
) -> Option<Light> {
	let on_a_clear_line = square == source.place
		|| (source.reaches(square) && line_is_clear(surroundings, source.place, square));
	if on_a_clear_line {
		Some(source.light_at(square))
	} else {
		round_corners.distance(square).map(|distance| source.light_at_distance(distance))
	}
}

/// The light of the sources on each square of `area`, row by row; black where none reaches. Each channel takes the largest of the sources (Li9).
pub fn light_of_sources(
	area: LightArea,
	sources: &[LightSource],
	surroundings: &dyn LightSurroundings,
) -> Vec<Light> {
	let mut field = vec![Light::BLACK; area.square_count()];
	for source in sources {
		splat(&mut field, area, source, surroundings);
	}
	field
}

fn splat(
	field: &mut [Light],
	area: LightArea,
	source: &LightSource,
	surroundings: &dyn LightSurroundings,
) {
	let reach = source.held_radius();
	let round_corners = distances_round_corners(source, surroundings);
	for y in source.place.1 - reach..=source.place.1 + reach {
		for x in source.place.0 - reach..=source.place.0 + reach {
			let Some(slot) = area.slot(x, y) else {
				continue;
			};
			if !surroundings.has_square(x, y) {
				continue;
			}
			if !could_add_light(source, field[slot], (x, y)) {
				continue;
			}
			if let Some(light) = light_reaching(source, &round_corners, surroundings, (x, y)) {
				field[slot] = field[slot].brightest_of(light);
			}
		}
	}
}

/// What one straight step and one diagonal step add to the distance light has travelled (the octagon distance of Li8 is the shortest way over open
/// ground made of them).
const DIAGONAL_STEP: f32 = std::f32::consts::SQRT_2;

/// How far light has travelled to the squares it reaches by the shortest way over squares it may cross, in steps to a side neighbour and steps across a
/// corner (the rule of [`step_is_clear`] for a step across a corner), held to the source's radius.
struct TravelledDistances {
	low: (i32, i32),
	side: i32,
	distance: Vec<Option<f32>>,
}

impl TravelledDistances {
	fn distance(
		&self,
		(x, y): (i32, i32),
	) -> Option<f32> {
		let (column, row) = (x - self.low.0, y - self.low.1);
		if !(0..self.side).contains(&column) || !(0..self.side).contains(&row) {
			return None;
		}
		self.distance[(row * self.side + column) as usize]
	}
}

/// A square waiting to be settled: the distance light has travelled to it, then its place; the nearest comes first.
type Waiting = std::cmp::Reverse<(OrderedDistance, (i32, i32))>;

/// A distance that can be ordered: the distances here are finite, never not-a-number.
#[derive(Debug, Clone, Copy, PartialEq)]
struct OrderedDistance(f32);

impl Eq for OrderedDistance {}

impl PartialOrd for OrderedDistance {
	fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
		Some(self.cmp(other))
	}
}

impl Ord for OrderedDistance {
	fn cmp(&self, other: &Self) -> std::cmp::Ordering {
		self.0.total_cmp(&other.0)
	}
}

/// The distances light travels from the source to the squares round the corners of walls: a lamp beside a wall lights the squares past its end by
/// the way round, a straight step costing one and a step across a corner the square root of two, as the octagon distance does over open ground.
// pzr:dev D720 the light of a source reaches a square round a wall's corner by the shortest way round (one per straight step, the square root of two per step across a corner), fitted to the stock's squares beside the garage's wall lamp; where the line to the source is clear it is the octagon distance of Li8
fn distances_round_corners(
	source: &LightSource,
	surroundings: &dyn LightSurroundings,
) -> TravelledDistances {
	let radius = source.held_radius() as f32;
	let reach = source.held_radius();
	let side = 2 * reach + 1;
	let low = (source.place.0 - reach, source.place.1 - reach);
	let mut travelled = TravelledDistances {
		low,
		side,
		distance: vec![None; (side * side) as usize],
	};
	let mut waiting: std::collections::BinaryHeap<Waiting> = std::collections::BinaryHeap::new();
	waiting.push(std::cmp::Reverse((OrderedDistance(0.0), source.place)));
	travelled.set(source.place, 0.0);
	while let Some(std::cmp::Reverse((OrderedDistance(so_far), at))) = waiting.pop() {
		if travelled.distance(at).is_some_and(|best| best < so_far) {
			continue;
		}
		for (dx, dy) in AROUND_STEPS {
			let next = (at.0 + dx, at.1 + dy);
			let step = if dx == 0 || dy == 0 {
				1.0
			} else {
				DIAGONAL_STEP
			};
			let total = so_far + step;
			let nearer = travelled.distance(next).is_none_or(|best| total < best);
			if total < radius && nearer && step_is_clear(surroundings, at, next) {
				travelled.set(next, total);
				waiting.push(std::cmp::Reverse((OrderedDistance(total), next)));
			}
		}
	}
	travelled
}

impl TravelledDistances {
	fn set(
		&mut self,
		(x, y): (i32, i32),
		distance: f32,
	) {
		let (column, row) = (x - self.low.0, y - self.low.1);
		if (0..self.side).contains(&column) && (0..self.side).contains(&row) {
			self.distance[(row * self.side + column) as usize] = Some(distance);
		}
	}
}

/// The eight steps to a neighbour.
const AROUND_STEPS: [(i32, i32); 8] =
	[(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)];

#[cfg(test)]
mod tests {
	use super::*;
	use crate::logic::surroundings::EdgeLight;

	/// A field of open squares with a wall between column 5 and column 6 from row 0 to row 7.
	struct Walled;

	impl LightSurroundings for Walled {
		fn has_square(&self, x: i32, y: i32) -> bool {
			(0..20).contains(&x) && (0..20).contains(&y)
		}
		fn is_open_to_sky(&self, _: i32, _: i32) -> bool {
			true
		}
		fn is_seen(&self, _: i32, _: i32) -> bool {
			true
		}
		fn edge_between(&self, from: (i32, i32), to: (i32, i32)) -> EdgeLight {
			let crosses_wall = from.1 == to.1 && from.1 < 8 && from.0.min(to.0) == 5 && from.0 != to.0;
			if crosses_wall {
				EdgeLight::Stopped
			} else {
				EdgeLight::Passes
			}
		}
	}

	#[test]
	fn light_does_not_pass_a_wall_and_is_weaker_round_its_end() {
		let source = LightSource::of_tile((4, 4), [128, 128, 128], 14);
		let field = light_of_sources(LightArea::new((0, 0), (20, 20)), &[source], &Walled);
		let at = |x: i32, y: i32| field[LightArea::new((0, 0), (20, 20)).slot(x, y).unwrap()];
		assert_eq!(at(4, 4), Light::FULL);
		assert!(at(3, 4).red > 0);
		assert!(at(7, 4).red < at(3, 4).red, "behind the wall: only by the way round its end");
		assert!(at(7, 14).red > 0, "past the wall's end");
	}

	#[test]
	fn light_goes_round_the_end_of_a_wall_by_the_way_round() {
		// the wall of `Walled` ends at row 8; a source at (4, 7) lights (6, 7), on the far side, by the way round its end:
		// across the corner to (5, 8) (one step across a corner), along to (6, 8) and up to (6, 7) (two straight steps)
		let source = LightSource::of_tile((4, 7), [128, 128, 128], 14);
		let field = light_of_sources(LightArea::new((0, 0), (20, 20)), &[source], &Walled);
		let at = |x: i32, y: i32| field[LightArea::new((0, 0), (20, 20)).slot(x, y).unwrap()];
		let by_the_way_round = DIAGONAL_STEP + 2.0;
		assert_eq!(at(6, 7), source.light_at_distance(by_the_way_round));
		assert!(at(6, 7).red > 0);
		assert_eq!(at(6, 8), source.light_at((6, 8)), "the end of the wall: the line is clear");
	}

	/// Open squares with a window with a shut curtain in the wall between column 5 and column 6 at row 4, and the wall closed elsewhere.
	struct Curtained;

	impl LightSurroundings for Curtained {
		fn has_square(&self, x: i32, y: i32) -> bool {
			(0..20).contains(&x) && (0..9).contains(&y)
		}
		fn is_open_to_sky(&self, _: i32, _: i32) -> bool {
			true
		}
		fn is_seen(&self, _: i32, _: i32) -> bool {
			true
		}
		fn edge_between(&self, from: (i32, i32), to: (i32, i32)) -> EdgeLight {
			let crosses_the_wall = from.1 == to.1 && from.0.min(to.0) == 5 && from.0 != to.0;
			match (crosses_the_wall, from.1) {
				(true, 4) => EdgeLight::ThroughShutCurtain,
				(true, _) => EdgeLight::Stopped,
				_ => EdgeLight::Passes,
			}
		}
	}

	#[test]
	fn a_lamp_does_not_light_through_a_shut_curtain() {
		let source = LightSource::of_tile((4, 4), [128, 128, 128], 14);
		let field = light_of_sources(LightArea::new((0, 0), (20, 20)), &[source], &Curtained);
		let at = |x: i32, y: i32| field[LightArea::new((0, 0), (20, 20)).slot(x, y).unwrap()];
		assert_eq!(at(6, 4), Light::BLACK, "the square behind the shut curtain");
		assert_eq!(at(8, 4), Light::BLACK, "and the ones beyond it");
		assert!(at(3, 4).red > 0);
	}

	#[test]
	fn two_sources_give_the_larger_not_the_sum() {
		let near = LightSource::of_tile((2, 2), [128, 128, 128], 4);
		let also = LightSource::of_tile((6, 2), [128, 128, 128], 4);
		let field = light_of_sources(LightArea::new((0, 0), (20, 20)), &[near, also], &Walled);
		let middle = field[LightArea::new((0, 0), (20, 20)).slot(4, 2).unwrap()];
		assert_eq!(middle, near.light_at((4, 2)), "101 and 101 give 101");
	}
}
