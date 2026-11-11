//! The light every source of an area gives each square, with the line of sight between source and square (`spec/render/lighting-sources.md`
//! LT1, `lighting.md` Li9, Li15: light does not pass a wall).

use super::light::Light;
use super::source::LightSource;
use super::surroundings::LightSurroundings;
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
		return surroundings.edge_between(from, to).lets_light_through();
	}
	let via_x = (from.0 + dx, from.1);
	let via_y = (from.0, from.1 + dy);
	[via_x, via_y].iter().all(|&corner| {
		surroundings.has_square(corner.0, corner.1)
			&& surroundings.edge_between(from, corner).lets_light_through()
			&& surroundings.edge_between(corner, to).lets_light_through()
	})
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
	for y in source.place.1 - reach..=source.place.1 + reach {
		for x in source.place.0 - reach..=source.place.0 + reach {
			let Some(slot) = area.slot(x, y) else {
				continue;
			};
			if inside[slot] || !surroundings.has_square(x, y) || !source.reaches((x, y)) {
				continue;
			}
			let light = source.light_at((x, y));
			if light.brightest_of(field[slot]) != field[slot]
				&& line_is_clear(surroundings, source.place, (x, y))
			{
				field[slot] = field[slot].brightest_of(light);
			}
		}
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
	for y in source.place.1 - reach..=source.place.1 + reach {
		for x in source.place.0 - reach..=source.place.0 + reach {
			let Some(slot) = area.slot(x, y) else {
				continue;
			};
			if !surroundings.has_square(x, y) || !source.reaches((x, y)) {
				continue;
			}
			if (x, y) == source.place || line_is_clear(surroundings, source.place, (x, y)) {
				field[slot] = field[slot].brightest_of(source.light_at((x, y)));
			}
		}
	}
}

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
	fn light_does_not_pass_a_wall_and_goes_round_its_end() {
		let source = LightSource::of_tile((4, 4), [128, 128, 128], 14);
		let field = light_of_sources(LightArea::new((0, 0), (20, 20)), &[source], &Walled);
		let at = |x: i32, y: i32| field[LightArea::new((0, 0), (20, 20)).slot(x, y).unwrap()];
		assert_eq!(at(4, 4), Light::FULL);
		assert!(at(3, 4).red > 0);
		assert_eq!(at(7, 4), Light::BLACK, "behind the wall");
		assert!(at(7, 14).red > 0, "past the wall's end");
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
