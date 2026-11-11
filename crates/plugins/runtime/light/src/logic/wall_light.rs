//! The four colours of a wall quad (`spec/render/lighting-draw.md` LD2, quirk Q295).

use super::light::Light;

/// LD2: a nudged corner is multiplied by this where it is at least the corner it is compared with, and by [`NUDGE_DOWN`] where it is lower.
/// Source only (open question LD-Q1: no picture of a wall at uniform light was measured).
const NUDGE_UP: f32 = 1.045;
const NUDGE_DOWN: f32 = 0.955;

/// Which walls a piece holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WallSides {
	pub north: bool,
	pub west: bool,
}

/// A colour nudged against the one it is compared with, per channel, held to full light.
fn nudged(
	colour: Light,
	against: Light,
) -> Light {
	let channel = |value: u8, other: u8| {
		let factor = if value >= other {
			NUDGE_UP
		} else {
			NUDGE_DOWN
		};
		(f32::from(value) * factor).round().min(255.0) as u8
	};
	Light::new(
		channel(colour.red, against.red),
		channel(colour.green, against.green),
		channel(colour.blue, against.blue),
	)
}

/// The colours at the corners of a wall piece's quad, in the order top left, top right, bottom right, bottom left of the picture, from the
/// square's four floor vertices and four upper vertices (`floor[0..4]`: north-west, north-east, south-east, south-west).
///
/// A north wall stands between the north-west corner (its left end) and the north-east one: bottom left is floor vertex 0, bottom right vertex 1,
/// top left upper vertex 4 and top right upper vertex 5. A west wall stands between the south-west corner (its left end on the screen) and the
/// north-west one: bottom left vertex 3, bottom right vertex 0, top left upper vertex 7, top right upper vertex 4. A corner piece holds both
/// walls and spans the two far ends: bottom left vertex 3, bottom right vertex 1, top left 7, top right 5.
/// With `nudge` two of the four corners are nudged: floor vertex 0 against upper vertex 4 and upper vertex 5 against floor vertex 1 (west
/// wall: 0 against 4 and 7 against 3). Without it the colours are the vertices as they are.
pub fn wall_corner_lights(
	floor: [Light; 4],
	upper: [Light; 4],
	sides: WallSides,
	nudge: bool,
) -> [Light; 4] {
	let (bottom_left, bottom_right, top_left, top_right) = match (sides.north, sides.west) {
		(true, false) => (floor[0], floor[1], upper[0], upper[1]),
		(false, true) => (floor[3], floor[0], upper[3], upper[0]),
		_ => (floor[3], floor[1], upper[3], upper[1]),
	};
	if !nudge {
		return [top_left, top_right, bottom_right, bottom_left];
	}
	// pzr:quirk Q295 faithful.render.lighting two of the four corners of a wall quad are lit 4.5 percent brighter or dimmer than the vertices say
	match (sides.north, sides.west) {
		(true, false) => {
			[top_left, nudged(top_right, bottom_right), bottom_right, nudged(bottom_left, top_left)]
		}
		(false, true) => {
			[nudged(top_left, bottom_left), top_right, nudged(bottom_right, top_right), bottom_left]
		}
		_ => [
			nudged(top_left, bottom_left),
			nudged(top_right, bottom_right),
			bottom_right,
			bottom_left,
		],
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	const NORTH: WallSides = WallSides {
		north: true,
		west: false,
	};

	#[test]
	fn ld2_at_uniform_light_two_corners_are_four_and_a_half_percent_brighter() {
		let uniform = [Light::grey(200); 4];
		let [top_left, top_right, bottom_right, bottom_left] =
			wall_corner_lights(uniform, uniform, NORTH, true);
		assert_eq!([top_left, bottom_right], [Light::grey(200); 2]);
		assert_eq!([top_right, bottom_left], [Light::grey(209); 2], "200 times 1.045");
	}

	#[test]
	fn ld2_a_nudged_corner_is_held_to_full_light() {
		let full = [Light::FULL; 4];
		let corners = wall_corner_lights(full, full, NORTH, true);
		assert_eq!(corners, [Light::FULL; 4]);
	}

	#[test]
	fn ld2_a_lower_corner_is_nudged_down() {
		let floor = [Light::grey(200); 4];
		let upper = [Light::grey(210); 4];
		let [_, top_right, _, bottom_left] = wall_corner_lights(floor, upper, NORTH, true);
		assert_eq!(
			bottom_left,
			Light::grey(191),
			"floor vertex 0 is below upper vertex 4: 200 times 0.955"
		);
		assert_eq!(
			top_right,
			Light::grey(219),
			"upper vertex 5 is above floor vertex 1: 210 times 1.045"
		);
	}

	#[test]
	fn without_the_nudge_the_wall_takes_the_vertices_as_they_are() {
		let floor = [Light::grey(10), Light::grey(20), Light::grey(30), Light::grey(40)];
		let upper = [Light::grey(50), Light::grey(60), Light::grey(70), Light::grey(80)];
		assert_eq!(
			wall_corner_lights(floor, upper, NORTH, false),
			[Light::grey(50), Light::grey(60), Light::grey(20), Light::grey(10)]
		);
	}

	#[test]
	fn a_west_wall_runs_from_the_south_west_corner_to_the_north_west_one() {
		let floor = [Light::grey(10), Light::grey(20), Light::grey(30), Light::grey(40)];
		let west = WallSides {
			north: false,
			west: true,
		};
		let [top_left, top_right, bottom_right, bottom_left] =
			wall_corner_lights(floor, floor, west, false);
		assert_eq!([bottom_left, bottom_right], [Light::grey(40), Light::grey(10)]);
		assert_eq!([top_left, top_right], [Light::grey(40), Light::grey(10)]);
	}
}
