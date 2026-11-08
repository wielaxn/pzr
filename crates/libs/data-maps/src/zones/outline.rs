//! The outline of a polyline that has a width, and its bounds (spec map-extras.md Z6, Z7).
//!
//! Measured on the 664 street polylines of experiment E23 (every bounds value equal): the line is drawn with
//! square ends and mitred corners, half the width to each side, around the path moved by half a square when the
//! width is odd (so an odd width covers whole squares); corners count to a thousandth of a square (a corner
//! 0.0002 short of a whole number is on it, 0.0009 short is not); the bounds start at the floor of the lowest
//! corner and end two squares after the floor of the highest.

/// A point of the outline.
type Point = (f64, f64);

/// Z7: squares added after the floor of the highest corner to make the far edge of the bounds.
const FAR_EDGE_MARGIN: i32 = 2;
/// Corners are rounded to this many parts of a square before the bounds are taken.
const CORNER_PARTS_PER_SQUARE: f64 = 1000.0;
/// The length of the summed corner normals below which two joined directions are taken as a turn back on itself.
const MOST_PARALLEL_SUM: f64 = 1.0e-6;

/// The integer bounds of a zone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bounds {
	pub x: i32,
	pub y: i32,
	pub width: i32,
	pub height: i32,
}

/// A polyline with a width, as a closed outline.
#[derive(Debug, Clone, PartialEq)]
pub struct WidenedLine {
	outline: Vec<Point>,
}

impl WidenedLine {
	/// The outline of a path of flat x, y values; `None` for fewer than two different points, a width below 1
	/// or a value that is not a finite number.
	pub fn new(values: &[f64], width: i32) -> Option<WidenedLine> {
		if width < 1 || values.iter().any(|v| !v.is_finite()) {
			return None;
		}
		let shift = if width % 2 == 1 { 0.5 } else { 0.0 };
		let mut path: Vec<Point> = Vec::new();
		for pair in values.as_chunks::<2>().0 {
			let point = (pair[0] + shift, pair[1] + shift);
			if path.last() != Some(&point) {
				path.push(point);
			}
		}
		if path.len() < 2 {
			return None;
		}
		Some(WidenedLine {
			outline: outline_of(&path, f64::from(width) / 2.0),
		})
	}

	/// Z7: the bounds of the outline.
	pub fn bounds(&self) -> Bounds {
		let (mut low, mut high) = ((f64::MAX, f64::MAX), (f64::MIN, f64::MIN));
		for &(x, y) in &self.outline {
			low = (low.0.min(x), low.1.min(y));
			high = (high.0.max(x), high.1.max(y));
		}
		let whole = |v: f64| {
			(v * CORNER_PARTS_PER_SQUARE)
				.round()
				.div_euclid(CORNER_PARTS_PER_SQUARE) as i32
		};
		let (x, y) = (whole(low.0), whole(low.1));
		Bounds {
			x,
			y,
			width: whole(high.0) + FAR_EDGE_MARGIN - x,
			height: whole(high.1) + FAR_EDGE_MARGIN - y,
		}
	}

	/// Whether a point is inside the outline.
	pub fn holds_point(&self, x: f64, y: f64) -> bool {
		let flat: Vec<f64> = self.outline.iter().flat_map(|&(px, py)| [px, py]).collect();
		polygon_holds_point(&flat, x, y)
	}
}

fn unit_direction(from: Point, to: Point) -> Point {
	let (dx, dy) = (to.0 - from.0, to.1 - from.1);
	let length = (dx * dx + dy * dy).sqrt();
	(dx / length, dy / length)
}

fn normal_of(direction: Point) -> Point {
	(-direction.1, direction.0)
}

/// The offset from a path point to its left corner; the right corner is the same offset the other way.
fn corner_offset(path: &[Point], index: usize, half: f64) -> Point {
	let last = path.len() - 1;
	if index == 0 || index == last {
		let direction = if index == 0 {
			unit_direction(path[0], path[1])
		} else {
			unit_direction(path[last - 1], path[last])
		};
		let normal = normal_of(direction);
		return (normal.0 * half, normal.1 * half);
	}
	let before = normal_of(unit_direction(path[index - 1], path[index]));
	let after = normal_of(unit_direction(path[index], path[index + 1]));
	let sum = (before.0 + after.0, before.1 + after.1);
	let sum_length = (sum.0 * sum.0 + sum.1 * sum.1).sqrt();
	if sum_length < MOST_PARALLEL_SUM {
		return (before.0 * half, before.1 * half);
	}
	let mid = (sum.0 / sum_length, sum.1 / sum_length);
	let cosine = mid.0 * before.0 + mid.1 * before.1;
	(mid.0 * half / cosine, mid.1 * half / cosine)
}

fn outline_of(path: &[Point], half: f64) -> Vec<Point> {
	let mut left = Vec::with_capacity(path.len());
	let mut right = Vec::with_capacity(path.len());
	for (index, &(x, y)) in path.iter().enumerate() {
		let offset = corner_offset(path, index, half);
		left.push((x + offset.0, y + offset.1));
		right.push((x - offset.0, y - offset.1));
	}
	right.reverse();
	left.extend(right);
	left
}

/// Whether a point is inside a polygon given as flat x, y values (even-odd rule). Fewer than three points hold
/// nothing.
pub fn polygon_holds_point(values: &[f64], x: f64, y: f64) -> bool {
	let points: Vec<(f64, f64)> = values
		.as_chunks::<2>()
		.0
		.iter()
		.map(|p| (p[0], p[1]))
		.collect();
	if points.len() < 3 {
		return false;
	}
	let mut inside = false;
	let mut previous = points[points.len() - 1];
	for &current in &points {
		let crosses = (current.1 > y) != (previous.1 > y);
		if crosses {
			let at_x =
				previous.0 + (y - previous.1) / (current.1 - previous.1) * (current.0 - previous.0);
			if x < at_x {
				inside = !inside;
			}
		}
		previous = current;
	}
	inside
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn a_diagonal_line_of_even_width_has_the_measured_bounds() {
		// E23: a street of width 6 from (6563, 5440) to (6568, 5445) has the bounds 6560, 5437, 12 by 12.
		let line = WidenedLine::new(&[6563.0, 5440.0, 6568.0, 5445.0], 6).unwrap();
		assert_eq!(
			line.bounds(),
			Bounds {
				x: 6560,
				y: 5437,
				width: 12,
				height: 12
			}
		);
	}

	#[test]
	fn a_diagonal_line_of_odd_width_has_the_measured_bounds() {
		// E23: width 5 from (5258, 5503) to (5224, 5536): 5222, 5501, 40 by 39.
		let line = WidenedLine::new(&[5258.0, 5503.0, 5224.0, 5536.0], 5).unwrap();
		assert_eq!(
			line.bounds(),
			Bounds {
				x: 5222,
				y: 5501,
				width: 40,
				height: 39
			}
		);
	}

	#[test]
	fn a_corner_is_mitred_so_the_inside_of_the_bend_is_held() {
		let line = WidenedLine::new(&[0.0, 0.0, 10.0, 0.0, 10.0, 10.0], 4).unwrap();
		assert!(line.holds_point(5.5, 0.5));
		assert!(line.holds_point(10.5, 5.5));
		assert!(line.holds_point(11.5, -1.5), "the mitred corner");
		assert!(!line.holds_point(5.5, 5.5));
	}

	#[test]
	fn a_line_needs_two_different_points_and_a_width() {
		assert!(WidenedLine::new(&[1.0, 1.0], 4).is_none());
		assert!(WidenedLine::new(&[1.0, 1.0, 1.0, 1.0], 4).is_none());
		assert!(WidenedLine::new(&[0.0, 0.0, 5.0, 0.0], 0).is_none());
		assert!(WidenedLine::new(&[0.0, 0.0, f64::NAN, 0.0], 3).is_none());
		assert!(WidenedLine::new(&[0.0, 0.0, 5.0], 3).is_none());
	}

	#[test]
	fn a_polygon_holds_points_inside_and_few_points_hold_nothing() {
		let square = [0.0, 0.0, 4.0, 0.0, 4.0, 4.0, 0.0, 4.0];
		assert!(polygon_holds_point(&square, 2.0, 2.0));
		assert!(!polygon_holds_point(&square, 5.0, 2.0));
		assert!(!polygon_holds_point(&[0.0, 0.0, 4.0, 0.0], 1.0, 0.0));
		assert!(!polygon_holds_point(&[], 0.0, 0.0));
	}
}
