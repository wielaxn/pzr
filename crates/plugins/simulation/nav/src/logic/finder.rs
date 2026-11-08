//! The path finder: one pure query over a [`NavView`] that answers a [`PathRequest`] (spec N1 to N15).
//!
//! The route is the straight run when it is clear (N8); otherwise the grid route (N10); the player's grid route is then
//! smoothed once (N11). The finder owns its search buffers and reuses them, so a request allocates nothing once the
//! buffers have grown to the size of the area it works in. It reads the view only; characters and fire do not enter into
//! a route (N14).

use pz_world::view::SquarePos;

use crate::logic::clearance::run_is_clear;
use crate::logic::hull::{Hull, HullLinks};
use crate::logic::request::{CornerPoint, PathAnswer, PathRequest, PathStatus, Route};
use crate::logic::route::{Corner, corners_of_grid_route, flat_distance, runs_clear, smooth_once};
use crate::logic::search::{GridSearch, GridStep, SearchBuffers};
use crate::logic::squares::{Bounds, DirectSquares, Squares, WindowCache};
use crate::logic::steps::{Cell, StepRules};
use crate::logic::tunables::Tunables;
use crate::logic::view::{Actor, NavSquare, NavView, VehicleHull};

/// Squares round the box of start and goal that a search may use, so a route can leave the box to get round something.
pub const SEARCH_MARGIN_SQUARES: i32 = 24;
/// The longest side of a search box. A goal farther than this is reached in legs (an extension point: the original has no
/// distance limit, spec N15, and the part over unloaded ground is a straight run).
pub const MAX_SEARCH_SIDE_SQUARES: i32 = 512;
/// How far one leg of a long route reaches towards the goal, in squares along the larger axis.
const LEG_REACH_SQUARES: i32 = MAX_SEARCH_SIDE_SQUARES / 2 - SEARCH_MARGIN_SQUARES;

// pzr:dev D021 known route differences remain: equal routes round a symmetric obstacle, long routes, stairs links and erosion trees that do not block
/// Answers route requests. Keep one and reuse it.
pub struct PathFinder {
	tunables: Tunables,
	window: WindowCache,
	search: SearchBuffers,
	grid: Vec<GridStep>,
	zombie_corners: Vec<Corner>,
	leg_corners: Vec<Corner>,
	all_corners: Vec<Corner>,
	view_hulls: Vec<VehicleHull>,
	hulls: Vec<Hull>,
	links: HullLinks,
}

impl Default for PathFinder {
	fn default() -> PathFinder {
		PathFinder::new(Tunables::default())
	}
}

impl PathFinder {
	/// A finder with the given numbers.
	pub fn new(tunables: Tunables) -> PathFinder {
		PathFinder {
			tunables,
			window: WindowCache::default(),
			search: SearchBuffers::default(),
			grid: Vec::new(),
			zombie_corners: Vec::new(),
			leg_corners: Vec::new(),
			all_corners: Vec::new(),
			view_hulls: Vec::new(),
			hulls: Vec::new(),
			links: HullLinks::default(),
		}
	}

	/// How many squares the last search settled (diagnostics; 0 when the straight run was taken).
	pub fn last_search_expansions(&self) -> u32 {
		self.search.expanded
	}

	/// The numbers in use.
	pub fn tunables(&self) -> &Tunables {
		&self.tunables
	}

	/// Answers a request, owning the route it returns.
	pub fn find(
		&mut self,
		view: &dyn NavView,
		request: &PathRequest,
	) -> PathAnswer {
		let mut route = Route::default();
		match self.find_into(view, request, &mut route) {
			PathStatus::Found => PathAnswer::Found(route),
			PathStatus::Failed => PathAnswer::Failed,
			PathStatus::Arrived => PathAnswer::Arrived,
		}
	}

	/// Answers a request, writing the route into `route` (cleared first); nothing is allocated once the buffers are big enough.
	pub fn find_into(
		&mut self,
		view: &dyn NavView,
		request: &PathRequest,
		route: &mut Route,
	) -> PathStatus {
		route.clear();
		if request.start == request.goal {
			return PathStatus::Arrived;
		}
		if !self.endpoints_are_usable(view, request) {
			return PathStatus::Failed;
		}
		let near = is_within_one_leg(request);
		if near {
			self.open_window(view, from_cell(request.start), from_cell(request.goal));
		}
		if self.straight_run_is_clear(view, request, near) {
			write_straight_route(request, route);
			return PathStatus::Found;
		}
		if !self.plan_in_legs(view, request, near) {
			return PathStatus::Failed;
		}
		write_route(&self.all_corners, route);
		PathStatus::Found
	}

	/// The start must exist and be a square a character may stand on; so must the goal, unless it lies on ground that is not loaded, where
	/// only a straight run can reach it (spec N15: the part over ground that is not loaded is a straight run).
	fn endpoints_are_usable(
		&self,
		view: &dyn NavView,
		request: &PathRequest,
	) -> bool {
		let may_stand_on =
			|square: NavSquare| self.tunables.may_end_on(square.obstacle, request.actor);
		view.nav_square(request.start).is_some_and(may_stand_on)
			&& view.nav_square(request.goal).is_none_or(may_stand_on)
	}

	/// Starts the cache over the box of a search and reads the vehicles in it.
	fn open_window(
		&mut self,
		view: &dyn NavView,
		from: Cell,
		target: Cell,
	) {
		let bounds = search_bounds(from, target);
		self.window.begin(bounds);
		self.view_hulls.clear();
		view.vehicle_hulls(bounds.low(), bounds.high(), &mut self.view_hulls);
		let half_width = self.tunables.half_width;
		self.hulls.clear();
		self.hulls.extend(self.view_hulls.iter().map(|hull| Hull::new(hull, half_width)));
		self.links.build(&self.hulls, view, |x, y, level| bounds.contains(x, y, level));
	}

	/// The straight run (spec N8). A run that fits one search box sees the vehicles in it; a longer one reads the view directly and
	/// does not (an extension point of the long routes).
	fn straight_run_is_clear(
		&mut self,
		view: &dyn NavView,
		request: &PathRequest,
		window_open: bool,
	) -> bool {
		if request.start.z != request.goal.z {
			return false;
		}
		let (a, b) = (centre(request.start), centre(request.goal));
		let (tunables, actor, level) = (&self.tunables, request.actor, request.start.z);
		if window_open {
			return run_is_clear(
				&mut self.window.over(view, &self.hulls),
				tunables,
				actor,
				level,
				a,
				b,
			);
		}
		run_is_clear(&mut DirectSquares(view), tunables, actor, level, a, b)
	}

	/// Plans the route leg by leg into `all_corners`; false when a leg has no route. `first_window_open`: the cache already covers
	/// the first leg.
	fn plan_in_legs(
		&mut self,
		view: &dyn NavView,
		request: &PathRequest,
		first_window_open: bool,
	) -> bool {
		self.all_corners.clear();
		let mut from = from_cell(request.start);
		let goal = from_cell(request.goal);
		let mut window_open = first_window_open;
		loop {
			let (leg_goal, is_last) = leg_target(from, goal);
			let (target, leaves_loaded_ground) =
				self.last_loaded_square_towards(view, from, leg_goal);
			if !window_open {
				self.open_window(view, from, target);
			}
			window_open = false;
			if target != from && !self.plan_leg(view, request.actor, from, target) {
				return false;
			}
			if target != from {
				append_leg(&mut self.all_corners, &self.leg_corners);
			}
			if leaves_loaded_ground {
				self.append_straight_tail(request, target);
				return true;
			}
			if is_last {
				return true;
			}
			from = target;
		}
	}

	/// The square a leg can really be planned to: `target` when it is loaded, else the last loaded square on the straight line from
	/// `from` towards it, and then the rest of the route is a straight run over ground that is not loaded (spec N15).
	fn last_loaded_square_towards(
		&self,
		view: &dyn NavView,
		from: Cell,
		target: Cell,
	) -> (Cell, bool) {
		if view.nav_square(SquarePos::new(target.0, target.1, target.2)).is_some() {
			return (target, false);
		}
		let reach = (target.0 - from.0).abs().max((target.1 - from.1).abs()).max(1);
		let mut last = from;
		for step in 1..=reach {
			let along = |start: i32, end: i32| {
				start + ((end - start) as i64 * i64::from(step) / i64::from(reach)) as i32
			};
			let cell = (along(from.0, target.0), along(from.1, target.1), from.2);
			if view.nav_square(SquarePos::new(cell.0, cell.1, cell.2)).is_none() {
				break;
			}
			last = cell;
		}
		(last, true)
	}

	/// Ends the route with a straight piece from the last planned square to the goal square's centre.
	fn append_straight_tail(
		&mut self,
		request: &PathRequest,
		from: Cell,
	) {
		let goal =
			Corner::centre_of((request.goal.x, request.goal.y, request.goal.z), Default::default());
		if self.all_corners.is_empty() {
			self.all_corners.push(Corner::centre_of(from, Default::default()));
		}
		self.all_corners.push(goal);
	}

	/// One search box: the grid route from `from` to `target`, smoothed for the player, into `leg_corners`. The cache is open.
	fn plan_leg(
		&mut self,
		view: &dyn NavView,
		actor: Actor,
		from: Cell,
		target: Cell,
	) -> bool {
		let bounds = self.window.bounds();
		let rules = StepRules {
			tunables: &self.tunables,
			actor,
			goal: target,
		};
		let mut search_squares = self.window.over_for_search(view, &self.hulls);
		let mut search = GridSearch {
			squares: &mut search_squares,
			bounds,
			rules: &rules,
			links: &self.links,
			buffers: &mut self.search,
		};
		if !search.run(from, &mut self.grid) {
			return false;
		}
		corners_of_grid_route(&self.grid, &mut self.zombie_corners);
		match actor {
			Actor::Zombie => self.leg_corners.clone_from(&self.zombie_corners),
			Actor::Player => smooth_for_player(
				&mut self.window.over(view, &self.hulls),
				&self.tunables,
				actor,
				&self.zombie_corners,
				&mut self.leg_corners,
			),
		}
		true
	}
}

/// The player's route: the straight run from start to goal when it is clear, else the corners smoothed once (spec N11).
fn smooth_for_player(
	squares: &mut impl Squares,
	tunables: &Tunables,
	actor: Actor,
	zombie_corners: &[Corner],
	out: &mut Vec<Corner>,
) {
	let (first, last) = (zombie_corners[0], zombie_corners[zombie_corners.len() - 1]);
	if runs_clear(squares, tunables, actor, &first, &last) {
		out.clear();
		out.extend([first, last]);
		return;
	}
	smooth_once(squares, tunables, actor, zombie_corners, out);
}

fn from_cell(pos: SquarePos) -> Cell {
	(pos.x, pos.y, pos.z)
}

/// Whether the goal is near enough for one search box.
fn is_within_one_leg(request: &PathRequest) -> bool {
	let reach =
		(request.goal.x - request.start.x).abs().max((request.goal.y - request.start.y).abs());
	reach <= LEG_REACH_SQUARES
}

fn centre(pos: SquarePos) -> (f64, f64) {
	(f64::from(pos.x) + 0.5, f64::from(pos.y) + 0.5)
}

fn write_straight_route(
	request: &PathRequest,
	route: &mut Route,
) {
	let a =
		Corner::centre_of((request.start.x, request.start.y, request.start.z), Default::default());
	let b = Corner::centre_of((request.goal.x, request.goal.y, request.goal.z), Default::default());
	route.points.extend([to_point(&a), to_point(&b)]);
	route.length = flat_distance(&a, &b);
}

fn write_route(
	corners: &[Corner],
	route: &mut Route,
) {
	route.points.extend(corners.iter().map(to_point));
	route.length = corners.windows(2).map(|pair| flat_distance(&pair[0], &pair[1])).sum();
}

fn to_point(corner: &Corner) -> CornerPoint {
	CornerPoint {
		x: corner.x as f32,
		y: corner.y as f32,
		level: corner.level,
		flags: corner.flags,
	}
}

/// Adds a leg to the route; a leg after the first starts at the point the last one ended on.
fn append_leg(
	all: &mut Vec<Corner>,
	leg: &[Corner],
) {
	let skip = usize::from(!all.is_empty());
	all.extend(leg.iter().skip(skip));
}

/// The goal of the next leg, and whether it is the goal itself.
fn leg_target(
	from: Cell,
	goal: Cell,
) -> (Cell, bool) {
	let (dx, dy) = (goal.0 - from.0, goal.1 - from.1);
	let reach = dx.abs().max(dy.abs());
	if reach <= LEG_REACH_SQUARES {
		return (goal, true);
	}
	let scale = f64::from(LEG_REACH_SQUARES) / f64::from(reach);
	let step = |delta: i32| (f64::from(delta) * scale).round() as i32;
	((from.0 + step(dx), from.1 + step(dy), from.2), false)
}

/// The box of one search: both ends, the levels between them, and the margin round it.
fn search_bounds(
	from: Cell,
	target: Cell,
) -> Bounds {
	let low_level = from.2.min(target.2);
	let high_level = from.2.max(target.2);
	Bounds::new(
		(
			from.0.min(target.0) - SEARCH_MARGIN_SQUARES,
			from.1.min(target.1) - SEARCH_MARGIN_SQUARES,
		),
		(
			from.0.max(target.0) + 1 + SEARCH_MARGIN_SQUARES,
			from.1.max(target.1) + 1 + SEARCH_MARGIN_SQUARES,
		),
		low_level,
		high_level - low_level + 1,
	)
}
