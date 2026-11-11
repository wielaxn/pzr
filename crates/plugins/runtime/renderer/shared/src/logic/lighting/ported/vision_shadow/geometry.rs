//! Where the vision polygon lies on the map (`vision-darkening.md` VD7): behind every wall piece and solid square as the player's exact
//! position sees it, and outside his view cone. All in map squares; y grows to the south. Track P.

use super::casters::{Edge, ShadowCasters};

/// How far a shadow reaches from what casts it, in squares (the loaded area is a little over 100 squares across).
pub const REACH_SQUARES: f64 = 70.0;
/// How far the cone's two edges reach from the player.
pub const CONE_REACH_SQUARES: f64 = 160.0;
/// The widest angle one triangle of the cone's outside covers.
const FAN_STEP: f64 = std::f64::consts::FRAC_PI_3;
/// A point this close to a wall's line gets no shadow from it: the shadow would be a sliver of no width.
const DEGENERATE: f64 = 1e-9;

/// A triangle on the map.
pub type Triangle = [(f64, f64); 3];

/// The player's field of view as the polygon uses it: the direction he looks in and the smallest cosine of the angle from it that is inside.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Cone {
	pub axis: (f64, f64),
	pub cosine_threshold: f64,
}

/// Every triangle of the polygon for a player at `player`: the shadows of the edges and the squares, then the outside of the cone.
pub fn shadow_triangles(
	player: (f64, f64),
	casters: &ShadowCasters,
	cone: Cone,
) -> Vec<Triangle> {
	let mut triangles = Vec::new();
	for edge in &casters.edges {
		triangles.extend(shadow_of_edge(player, *edge));
	}
	for &(x, y) in &casters.squares {
		triangles.extend(shadows_of_square(player, x, y));
	}
	triangles.extend(outside_of_cone(player, cone));
	triangles
}

/// The two triangles of the quad behind an edge: the edge, and its two ends pushed away from the player.
pub fn shadow_of_edge(
	player: (f64, f64),
	edge: Edge,
) -> Vec<Triangle> {
	let (a, b) = (edge.from(), edge.to());
	let cross = (a.0 - player.0) * (b.1 - player.1) - (a.1 - player.1) * (b.0 - player.0);
	if cross.abs() < DEGENERATE {
		return Vec::new();
	}
	let (far_a, far_b) = (pushed_away(player, a), pushed_away(player, b));
	vec![[a, b, far_b], [a, far_b, far_a]]
}

/// The two edges of a solid square that face the player (the west or east one, the north or south one), each with its shadow: the square itself and
/// what lies behind it are in the shadow. A square the player stands on casts nothing.
fn shadows_of_square(
	player: (f64, f64),
	x: i32,
	y: i32,
) -> Vec<Triangle> {
	let (west, north) = (f64::from(x), f64::from(y));
	let (east, south) = (west + 1.0, north + 1.0);
	let stands_on_it = player.0 >= west && player.0 < east && player.1 >= north && player.1 < south;
	if stands_on_it {
		return Vec::new();
	}
	let across = if west < player.0 {
		Edge::new((east, north), (east, south))
	} else {
		Edge::new((west, north), (west, south))
	};
	let along = if north < player.1 {
		Edge::new((west, south), (east, south))
	} else {
		Edge::new((west, north), (east, north))
	};
	[across, along].into_iter().flat_map(|edge| shadow_of_edge(player, edge)).collect()
}

fn pushed_away(
	player: (f64, f64),
	point: (f64, f64),
) -> (f64, f64) {
	let (dx, dy) = (point.0 - player.0, point.1 - player.1);
	let length = dx.hypot(dy);
	(point.0 + dx / length * REACH_SQUARES, point.1 + dy / length * REACH_SQUARES)
}

/// The sector of directions further than the cone's half angle from its axis, as a fan of triangles from the player.
pub fn outside_of_cone(
	player: (f64, f64),
	cone: Cone,
) -> Vec<Triangle> {
	if cone.cosine_threshold <= -1.0 {
		return Vec::new();
	}
	let half_angle = cone.cosine_threshold.min(1.0).acos();
	let axis_angle = cone.axis.1.atan2(cone.axis.0);
	let (from, to) = (axis_angle + half_angle, axis_angle + std::f64::consts::TAU - half_angle);
	let steps = (((to - from) / FAN_STEP).ceil() as usize).max(1);
	let point = |angle: f64| {
		(player.0 + angle.cos() * CONE_REACH_SQUARES, player.1 + angle.sin() * CONE_REACH_SQUARES)
	};
	(0..steps)
		.map(|step| {
			let first = from + (to - from) * step as f64 / steps as f64;
			let second = from + (to - from) * (step + 1) as f64 / steps as f64;
			[player, point(first), point(second)]
		})
		.collect()
}

#[cfg(test)]
mod tests {
	use super::*;

	fn inside(
		triangle: &Triangle,
		(x, y): (f64, f64),
	) -> bool {
		let sign = |a: (f64, f64), b: (f64, f64)| (b.0 - a.0) * (y - a.1) - (b.1 - a.1) * (x - a.0);
		let signs = [
			sign(triangle[0], triangle[1]),
			sign(triangle[1], triangle[2]),
			sign(triangle[2], triangle[0]),
		];
		signs.iter().all(|s| *s >= 0.0) || signs.iter().all(|s| *s <= 0.0)
	}

	fn covered(
		triangles: &[Triangle],
		point: (f64, f64),
	) -> bool {
		triangles.iter().any(|t| inside(t, point))
	}

	#[test]
	fn a_wall_shadows_the_ground_behind_it_and_not_the_ground_in_front() {
		let wall = Edge::new((0.0, 0.0), (4.0, 0.0));
		let shadow = shadow_of_edge((2.0, 3.0), wall);
		assert!(covered(&shadow, (2.0, -2.0)), "behind the wall");
		assert!(!covered(&shadow, (2.0, 1.0)), "in front of the wall");
		assert!(!covered(&shadow, (-3.0, -2.0)), "beside the wall's shadow");
	}

	#[test]
	fn the_shadow_of_a_wall_widens_with_the_distance() {
		let wall = Edge::new((0.0, 0.0), (4.0, 0.0));
		let shadow = shadow_of_edge((2.0, 2.0), wall);
		assert!(covered(&shadow, (-1.5, -3.0)), "wider than the wall far behind it");
		assert!(!covered(&shadow, (-1.5, -0.5)), "no wider just behind it");
	}

	#[test]
	fn a_player_on_the_line_of_a_wall_gets_no_shadow_from_it() {
		assert!(shadow_of_edge((8.0, 0.0), Edge::new((0.0, 0.0), (4.0, 0.0))).is_empty());
	}

	#[test]
	fn a_solid_square_shadows_itself_and_what_lies_behind_it() {
		let shadow = shadows_of_square((0.5, 5.5), 0, 0);
		assert!(covered(&shadow, (0.5, -3.0)), "behind the square");
		assert!(covered(&shadow, (0.5, 0.5)), "the square itself");
		assert!(!covered(&shadow, (0.5, 3.0)), "in front of it");
	}

	#[test]
	fn a_square_the_player_stands_on_casts_nothing() {
		assert!(shadows_of_square((0.5, 0.5), 0, 0).is_empty());
	}

	#[test]
	fn the_outside_of_the_cone_lies_behind_the_player_and_beside_the_axis() {
		let cone = Cone {
			axis: (1.0, 0.0),
			cosine_threshold: 0.5,
		};
		let outside = outside_of_cone((0.0, 0.0), cone);
		assert!(covered(&outside, (-5.0, 0.0)), "straight behind");
		assert!(covered(&outside, (0.0, 5.0)), "at right angles, 90 degrees is outside 60");
		assert!(!covered(&outside, (5.0, 0.0)), "ahead");
		assert!(!covered(&outside, (5.0, 4.0)), "39 degrees off the axis is inside 60");
	}

	#[test]
	fn a_cone_that_takes_in_every_direction_leaves_no_outside() {
		let all = Cone {
			axis: (0.0, 1.0),
			cosine_threshold: -1.0,
		};
		assert!(outside_of_cone((0.0, 0.0), all).is_empty());
	}
}
