//! The grid route (spec N10): a search over the squares guided by the straight-line distance to the goal, with equal-cost
//! routes kept in the order found and neighbours tried by rows. The queue key is rounded to single precision, which makes
//! near-equal keys equal so that the first-found rule decides them (the fitted tie rule: it reproduces 92.7 percent of the
//! measured corner lists; spec N10 and N23, open: sim.nav.tiebreak.001).
//!
//! Round a vehicle the search has extra nodes, the corners of its outline ([`HullLinks`]): a square that touches the vehicle's
//! blocked squares may step to a corner that sees it, and corners see each other along the outline.

use std::cmp::Reverse;
use std::collections::BinaryHeap;

use crate::logic::hull::HullLinks;
use crate::logic::squares::{Bounds, Squares};
use crate::logic::steps::{Cell, NEIGHBOUR_ORDER, Neighbourhood, StepRules};

/// A relaxation must beat the old cost by more than this to replace it.
const IMPROVEMENT_SLACK: f64 = 1e-9;
/// "No parent".
const NO_PARENT: u32 = u32::MAX;
const STRAIGHT_STEP_LENGTH: f64 = 1.0;
const DIAGONAL_STEP_LENGTH: f64 = std::f64::consts::SQRT_2;

/// One point of a grid route: a square centre, or a corner of a vehicle's outline.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GridStep {
	/// East-west position.
	pub x: f64,
	/// North-south position.
	pub y: f64,
	/// The level.
	pub level: i32,
	/// Whether the step that reached it crossed something that has to be opened, broken or climbed.
	pub crossed: bool,
	/// Whether it is a corner of a vehicle's outline (always a corner point of the route).
	pub outline_corner: bool,
}

impl GridStep {
	fn on_square(
		cell: Cell,
		crossed: bool,
	) -> GridStep {
		GridStep {
			x: f64::from(cell.0) + 0.5,
			y: f64::from(cell.1) + 0.5,
			level: cell.2,
			crossed,
			outline_corner: false,
		}
	}
}

#[derive(Clone, Copy)]
struct Node {
	seen: u32,
	closed: u32,
	cost: f64,
	parent: u32,
	crossed: bool,
}

const UNSEEN: Node = Node {
	seen: 0,
	closed: 0,
	cost: 0.0,
	parent: NO_PARENT,
	crossed: false,
};

/// The memory of the search, reused between requests.
#[derive(Default)]
pub struct SearchBuffers {
	nodes: Vec<Node>,
	generation: u32,
	queue: BinaryHeap<Reverse<(u32, u32, u32)>>,
	/// Squares settled by the last search (for diagnostics and timing notes).
	pub expanded: u32,
}

impl SearchBuffers {
	fn begin(
		&mut self,
		node_count: usize,
	) {
		self.generation = self.generation.wrapping_add(1);
		if self.generation == 0 {
			self.nodes.fill(UNSEEN);
			self.generation = 1;
		}
		if self.nodes.len() < node_count {
			self.nodes.resize(node_count, UNSEEN);
		}
		self.queue.clear();
		self.expanded = 0;
	}

	fn cost_of(
		&self,
		index: usize,
	) -> f64 {
		let node = &self.nodes[index];
		if node.seen == self.generation {
			node.cost
		} else {
			f64::INFINITY
		}
	}
}

/// The search of one request.
pub struct GridSearch<'a, S: Squares> {
	/// The squares.
	pub squares: &'a mut S,
	/// The box the search stays in.
	pub bounds: Bounds,
	/// The step rules.
	pub rules: &'a StepRules<'a>,
	/// The outline corners of the vehicles, and what they see.
	pub links: &'a HullLinks,
	/// The memory.
	pub buffers: &'a mut SearchBuffers,
}

impl<S: Squares> GridSearch<'_, S> {
	/// The shortest route from `start` to the rules' goal as points (start first), written into `route`; false when there is none.
	pub fn run(
		&mut self,
		start: Cell,
		route: &mut Vec<GridStep>,
	) -> bool {
		let goal = self.rules.goal;
		let (Some(start_index), Some(goal_index)) = (
			self.bounds.index(start.0, start.1, start.2),
			self.bounds.index(goal.0, goal.1, goal.2),
		) else {
			return false;
		};
		self.buffers.begin(self.bounds.volume() + self.links.corners.len());
		let generation = self.buffers.generation;
		let mut pushed = 0_u32;
		self.buffers.nodes[start_index] = Node {
			seen: generation,
			closed: 0,
			cost: 0.0,
			parent: NO_PARENT,
			crossed: false,
		};
		let first_key = distance_to_goal(square_centre(start), goal) as f32;
		self.buffers.queue.push(Reverse((first_key.to_bits(), pushed, start_index as u32)));
		while let Some(Reverse((_, _, index))) = self.buffers.queue.pop() {
			let index = index as usize;
			if self.buffers.nodes[index].closed == generation {
				continue;
			}
			self.buffers.nodes[index].closed = generation;
			self.buffers.expanded += 1;
			if index == goal_index {
				self.collect(goal_index, route);
				return true;
			}
			if index < self.bounds.volume() {
				let cell = self.bounds.position(index);
				self.relax_neighbours(index, cell, &mut pushed);
				self.relax_outline_corners(index, cell, &mut pushed);
			} else {
				self.relax_from_corner(index, &mut pushed);
			}
		}
		false
	}

	fn relax_neighbours(
		&mut self,
		index: usize,
		cell: Cell,
		pushed: &mut u32,
	) {
		let around = Neighbourhood::read(self.squares, cell);
		for (dx, dy) in NEIGHBOUR_ORDER {
			if let Some(step) = self.rules.flat_step(&around, cell, dx, dy) {
				let length = if dx != 0 && dy != 0 {
					DIAGONAL_STEP_LENGTH
				} else {
					STRAIGHT_STEP_LENGTH
				};
				let target = (cell.0 + dx, cell.1 + dy, cell.2);
				self.relax_square(index, target, length + step.extra_cost, step.crossing, pushed);
			}
		}
		for up in [true, false] {
			if let Some((landing, step)) = self.rules.stairs_step(self.squares, cell, up) {
				let length = STRAIGHT_STEP_LENGTH + step.extra_cost;
				self.relax_square(index, landing, length, step.crossing, pushed);
			}
		}
	}

	/// A square that touches a vehicle's blocked squares may step to the corners of the outline it sees.
	fn relax_outline_corners(
		&mut self,
		index: usize,
		cell: Cell,
		pushed: &mut u32,
	) {
		if self.links.is_empty() {
			return;
		}
		for corner in self.links.corners_seen_from_square(cell) {
			let (position, level) = self.links.corners[corner as usize];
			let cost = distance_to_goal(square_centre(cell), position);
			let target = self.bounds.volume() + corner as usize;
			self.relax(index, target, position, level, cost, false, pushed);
		}
	}

	/// From a corner of an outline: along the outline to the corners it sees, and to the squares it sees.
	fn relax_from_corner(
		&mut self,
		index: usize,
		pushed: &mut u32,
	) {
		let corner = (index - self.bounds.volume()) as u32;
		let (from, _) = self.links.corners[corner as usize];
		for other in self.links.corners_seen_from(corner) {
			let (position, level) = self.links.corners[other as usize];
			let cost = distance_to_goal(from, position);
			let target = self.bounds.volume() + other as usize;
			self.relax(index, target, position, level, cost, false, pushed);
		}
		for cell in self.links.squares_seen_from(corner) {
			let Some(square) = self.squares.square(cell.0, cell.1, cell.2) else {
				continue;
			};
			if self.rules.can_enter(&square, cell) {
				let cost = distance_to_goal(from, square_centre(cell));
				self.relax_square(index, cell, cost, false, pushed);
			}
		}
	}

	fn relax_square(
		&mut self,
		from: usize,
		target: Cell,
		cost: f64,
		crossing: bool,
		pushed: &mut u32,
	) {
		let Some(target_index) = self.bounds.index(target.0, target.1, target.2) else {
			return;
		};
		self.relax(from, target_index, square_centre(target), target.2, cost, crossing, pushed);
	}

	#[allow(clippy::too_many_arguments)]
	fn relax(
		&mut self,
		from: usize,
		target_index: usize,
		position: (f64, f64),
		_level: i32,
		cost: f64,
		crossing: bool,
		pushed: &mut u32,
	) {
		let new_cost = self.buffers.nodes[from].cost + cost;
		if new_cost >= self.buffers.cost_of(target_index) - IMPROVEMENT_SLACK {
			return;
		}
		self.buffers.nodes[target_index] = Node {
			seen: self.buffers.generation,
			closed: self.buffers.nodes[target_index].closed,
			cost: new_cost,
			parent: from as u32,
			crossed: crossing,
		};
		*pushed += 1;
		let key = (new_cost + distance_to_goal(position, self.rules.goal)) as f32;
		self.buffers.queue.push(Reverse((key.to_bits(), *pushed, target_index as u32)));
	}

	fn collect(
		&self,
		goal_index: usize,
		route: &mut Vec<GridStep>,
	) {
		route.clear();
		let mut index = goal_index;
		loop {
			let node = &self.buffers.nodes[index];
			route.push(self.point_of(index, node.crossed));
			if node.parent == NO_PARENT {
				break;
			}
			index = node.parent as usize;
		}
		route.reverse();
		route[0].crossed = false;
	}

	fn point_of(
		&self,
		index: usize,
		crossed: bool,
	) -> GridStep {
		if index < self.bounds.volume() {
			return GridStep::on_square(self.bounds.position(index), crossed);
		}
		let (position, level) = self.links.corners[index - self.bounds.volume()];
		GridStep {
			x: position.0,
			y: position.1,
			level,
			crossed: false,
			outline_corner: true,
		}
	}
}

fn square_centre(cell: Cell) -> (f64, f64) {
	(f64::from(cell.0) + 0.5, f64::from(cell.1) + 0.5)
}

/// The straight distance from a point to another, or to the goal square's centre.
fn distance_to_goal(
	from: (f64, f64),
	to: impl Into<Target>,
) -> f64 {
	let to = to.into().0;
	let (dx, dy) = (from.0 - to.0, from.1 - to.1);
	(dx * dx + dy * dy).sqrt()
}

/// A point to measure to: given as a point or as a square.
struct Target((f64, f64));

impl From<(f64, f64)> for Target {
	fn from(point: (f64, f64)) -> Target {
		Target(point)
	}
}

impl From<Cell> for Target {
	fn from(cell: Cell) -> Target {
		Target(square_centre(cell))
	}
}
