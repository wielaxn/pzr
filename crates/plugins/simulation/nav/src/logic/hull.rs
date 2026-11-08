//! Vehicles as obstacles (spec N12 "Vehicle"; the fitted rule is the research model `model_paths.vehicle_route_length`, which reproduces
//! the 616 routes of `arena_vehicle_hulls`; the spec text for it, N27, is still to come).
//!
//! A parked vehicle is a rectangle seen from above. Two rules apply:
//!
//! - *Straight run:* the run is clear of the vehicle when the swept box (half width 0.3) does not enter the hull, that is when the
//!   segment does not enter the hull grown by the box ([`Hull::blocks_run`]).
//! - *Round the vehicle:* otherwise the route runs on whole free squares, those that do not overlap the bounding box of the outline
//!   (the hull grown by [`OUTLINE_MARGIN_SQUARES`] on every side), and may leave a square that touches a blocked one for a corner
//!   of the outline, run along the outline from corner to corner, and join another such square ([`HullLinks`]). The corner points are
//!   off the square centres, as the original's are.
//!
//! The outline distance and the use of the bounding box are the model's fitted values (open: the exact rule, sim.nav.vehicle.001).

use crate::logic::clearance::Point;
use crate::logic::steps::Cell;
use pz_world::view::SquarePos;

use crate::logic::view::{NavView, VehicleHull};

/// How far outside the hull the outline lies, on every side (research model, all 11 vehicle scripts).
pub const OUTLINE_MARGIN_SQUARES: f64 = 0.15;
/// A segment must enter a polygon by more than this to count as inside it.
const ENTER_SLACK: f64 = 1e-9;
/// A segment parallel to a side of a polygon, by less than this per unit.
const PARALLEL_SLACK: f64 = 1e-12;
/// The corners of the box swept along a run, in units of its half width.
const BOX_CORNERS: [(f64, f64); 4] = [(-1.0, -1.0), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)];

/// A vehicle's hull, with the shapes the rules use.
#[derive(Debug, Clone, PartialEq)]
pub struct Hull {
	/// The level the vehicle stands on.
	pub level: i32,
	grown: Vec<Point>,
	outline: [Point; 4],
	low: Point,
	high: Point,
}

impl Hull {
	/// The shapes of a hull as the view gives it; `half_width` is the half width of the swept box.
	pub fn new(
		hull: &VehicleHull,
		half_width: f64,
	) -> Hull {
		let outline = outline_of(&hull.corners);
		let box_corners = hull.corners.iter().flat_map(|&(x, y)| {
			BOX_CORNERS.iter().map(move |&(sx, sy)| (x + sx * half_width, y + sy * half_width))
		});
		let (low, high) = bounding_box(&outline);
		Hull {
			level: hull.level,
			grown: convex_hull(box_corners.collect()),
			outline,
			low,
			high,
		}
	}

	/// Whether a straight run from `a` to `b` enters the hull grown by the swept box.
	pub fn blocks_run(
		&self,
		a: Point,
		b: Point,
	) -> bool {
		segment_enters_convex(a, b, &self.grown)
	}

	/// Whether a square overlaps the bounding box of the outline, and so is blocked for the round-the-vehicle route.
	pub fn covers_square(
		&self,
		x: i32,
		y: i32,
	) -> bool {
		let (x, y) = (f64::from(x), f64::from(y));
		x + 1.0 > self.low.0 && x < self.high.0 && y + 1.0 > self.low.1 && y < self.high.1
	}

	/// The squares around the bounding box (one ring wider) as (x, y) ranges to look through, ends included.
	fn ring_ranges(&self) -> ((i32, i32), (i32, i32)) {
		let range = |low: f64, high: f64| (low.floor() as i32 - 1, high.ceil() as i32);
		(range(self.low.0, self.high.0), range(self.low.1, self.high.1))
	}
}

/// The outline: each corner moved outward along both its sides by the margin (the rectangle grown on every side).
fn outline_of(corners: &[Point; 4]) -> [Point; 4] {
	let unit = |from: Point, to: Point| {
		let (dx, dy) = (to.0 - from.0, to.1 - from.1);
		let length = dx.hypot(dy);
		(dx / length, dy / length)
	};
	std::array::from_fn(|i| {
		let corner = corners[i];
		let along_one = unit(corners[(i + 3) % 4], corner);
		let along_other = unit(corners[(i + 1) % 4], corner);
		(
			corner.0 + OUTLINE_MARGIN_SQUARES * (along_one.0 + along_other.0),
			corner.1 + OUTLINE_MARGIN_SQUARES * (along_one.1 + along_other.1),
		)
	})
}

fn bounding_box(points: &[Point]) -> (Point, Point) {
	points.iter().fold(
		((f64::INFINITY, f64::INFINITY), (f64::NEG_INFINITY, f64::NEG_INFINITY)),
		|(low, high), p| ((low.0.min(p.0), low.1.min(p.1)), (high.0.max(p.0), high.1.max(p.1))),
	)
}

/// The convex hull of the points, counter-clockwise (monotone chain).
fn convex_hull(mut points: Vec<Point>) -> Vec<Point> {
	points.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
	points.dedup();
	let turn = |o: Point, a: Point, b: Point| (a.0 - o.0) * (b.1 - o.1) - (a.1 - o.1) * (b.0 - o.0);
	let chain = |points: &mut dyn Iterator<Item = Point>| {
		let mut half: Vec<Point> = Vec::new();
		for p in points {
			while half.len() >= 2 && turn(half[half.len() - 2], half[half.len() - 1], p) <= 0.0 {
				half.pop();
			}
			half.push(p);
		}
		half.pop();
		half
	};
	let mut lower = chain(&mut points.iter().copied());
	lower.extend(chain(&mut points.iter().rev().copied()));
	lower
}

/// Whether the segment passes through the inside of the convex polygon (Cyrus-Beck clipping).
fn segment_enters_convex(
	a: Point,
	b: Point,
	polygon: &[Point],
) -> bool {
	let count = polygon.len();
	let area: f64 = (0..count)
		.map(|i| {
			let (p, q) = (polygon[i], polygon[(i + 1) % count]);
			p.0 * q.1 - q.0 * p.1
		})
		.sum();
	let sign = if area > 0.0 {
		1.0
	} else {
		-1.0
	};
	let (mut t_in, mut t_out) = (0.0_f64, 1.0_f64);
	let (dx, dy) = (b.0 - a.0, b.1 - a.1);
	for i in 0..count {
		let (p, q) = (polygon[i], polygon[(i + 1) % count]);
		let (nx, ny) = (-(q.1 - p.1) * sign, (q.0 - p.0) * sign);
		let side = (a.0 - p.0) * nx + (a.1 - p.1) * ny;
		let rate = dx * nx + dy * ny;
		if rate.abs() < PARALLEL_SLACK {
			if side <= ENTER_SLACK {
				return false;
			}
			continue;
		}
		let t = -side / rate;
		if rate > 0.0 {
			t_in = t_in.max(t);
		} else {
			t_out = t_out.min(t);
		}
		if t_in >= t_out - PARALLEL_SLACK {
			return false;
		}
	}
	t_out - t_in > ENTER_SLACK
}

/// The links between the outline corners and the free squares that touch the blocked ones, for all the hulls of a request.
#[derive(Debug, Default)]
pub struct HullLinks {
	/// The corners of all the outlines: position and level.
	pub corners: Vec<(Point, i32)>,
	/// Pairs of corners of one outline that see each other along the outline, both ways.
	corner_pairs: Vec<(u32, u32)>,
	/// Links from a corner to a free square, sorted by corner.
	by_corner: Vec<(u32, Cell)>,
	/// The same links sorted by square.
	by_cell: Vec<(Cell, u32)>,
}

impl HullLinks {
	/// Empties the links, keeping the memory.
	pub fn clear(&mut self) {
		self.corners.clear();
		self.corner_pairs.clear();
		self.by_corner.clear();
		self.by_cell.clear();
	}

	/// Builds the links of all the hulls of a request. `inside` says whether a square is inside the search box; the view says which
	/// squares exist. A link is made only where no vehicle's outline is entered, and only to squares no vehicle covers.
	pub fn build(
		&mut self,
		hulls: &[Hull],
		view: &dyn NavView,
		inside: impl Fn(i32, i32, i32) -> bool,
	) {
		self.clear();
		for hull in hulls {
			let first = self.corners.len() as u32;
			self.corners.extend(hull.outline.iter().map(|&corner| (corner, hull.level)));
			self.link_corners(hulls, hull, first);
			let ((x_low, x_high), (y_low, y_high)) = hull.ring_ranges();
			for x in x_low..=x_high {
				for y in y_low..=y_high {
					if inside(x, y, hull.level) && touches_blocked_square(hulls, hull, view, x, y) {
						self.link_square(hulls, hull, first, (x, y, hull.level));
					}
				}
			}
		}
		self.corner_pairs.sort_unstable();
		self.by_corner.sort_unstable();
		self.by_cell.sort_unstable();
	}

	fn link_corners(
		&mut self,
		hulls: &[Hull],
		hull: &Hull,
		first: u32,
	) {
		for i in 0..4 {
			for j in i + 1..4 {
				if segment_is_outside_outlines(hulls, hull.level, hull.outline[i], hull.outline[j])
				{
					self.corner_pairs.push((first + i as u32, first + j as u32));
					self.corner_pairs.push((first + j as u32, first + i as u32));
				}
			}
		}
	}

	fn link_square(
		&mut self,
		hulls: &[Hull],
		hull: &Hull,
		first: u32,
		cell: Cell,
	) {
		let centre = (f64::from(cell.0) + 0.5, f64::from(cell.1) + 0.5);
		for (i, &corner) in hull.outline.iter().enumerate() {
			if segment_is_outside_outlines(hulls, hull.level, centre, corner) {
				self.by_corner.push((first + i as u32, cell));
				self.by_cell.push((cell, first + i as u32));
			}
		}
	}

	/// The corners another corner sees along the outline.
	pub fn corners_seen_from(
		&self,
		corner: u32,
	) -> impl Iterator<Item = u32> + '_ {
		let start = self.corner_pairs.partition_point(|&(from, _)| from < corner);
		self.corner_pairs[start..]
			.iter()
			.take_while(move |&&(from, _)| from == corner)
			.map(|&(_, to)| to)
	}

	/// The squares a corner is linked to.
	pub fn squares_seen_from(
		&self,
		corner: u32,
	) -> impl Iterator<Item = Cell> + '_ {
		let start = self.by_corner.partition_point(|&(from, _)| from < corner);
		self.by_corner[start..]
			.iter()
			.take_while(move |&&(from, _)| from == corner)
			.map(|&(_, cell)| cell)
	}

	/// The corners a square is linked to.
	pub fn corners_seen_from_square(
		&self,
		cell: Cell,
	) -> impl Iterator<Item = u32> + '_ {
		let start = self.by_cell.partition_point(|&(from, _)| from < cell);
		self.by_cell[start..]
			.iter()
			.take_while(move |&&(from, _)| from == cell)
			.map(|&(_, corner)| corner)
	}

	/// Whether there are no vehicles.
	pub fn is_empty(&self) -> bool {
		self.corners.is_empty()
	}
}

/// Whether a segment enters no vehicle's outline on the level.
fn segment_is_outside_outlines(
	hulls: &[Hull],
	level: i32,
	a: Point,
	b: Point,
) -> bool {
	hulls
		.iter()
		.filter(|hull| hull.level == level)
		.all(|hull| !segment_enters_convex(a, b, &hull.outline))
}

/// A square no vehicle covers that exists and has an existing neighbour this hull covers.
fn touches_blocked_square(
	hulls: &[Hull],
	hull: &Hull,
	view: &dyn NavView,
	x: i32,
	y: i32,
) -> bool {
	let level = hull.level;
	let covered = |x: i32, y: i32| {
		hulls.iter().any(|other| other.level == level && other.covers_square(x, y))
	};
	if covered(x, y) || view.nav_square(SquarePos::new(x, y, level)).is_none() {
		return false;
	}
	(-1..=1).any(|dy| {
		(-1..=1).any(|dx| {
			(dx, dy) != (0, 0)
				&& hull.covers_square(x + dx, y + dy)
				&& view.nav_square(SquarePos::new(x + dx, y + dy, level)).is_some()
		})
	})
}
