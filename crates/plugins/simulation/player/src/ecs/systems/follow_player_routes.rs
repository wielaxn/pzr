//! Movement stage: the player's walks are taken on a tick: the route is taken from the path service when it is back, the player is steered along it,
//! a closed door on it is opened, the last of the way is crept and the walk is reported as over (spec player-locomotion PL-P1 to PL-P6).

use pz_actors::placement::Position;
use pz_actors::{LocalPlayer, PathGoal, PathProgress, WindowClimb};
use pz_entities::hecs::Entity;
use pz_entities::{Commands, Query, Res, ResMut, Time};
use pz_nav::{PathAnswer, PathService};
use pz_world::Terrain;

use crate::ecs::components::{FollowStage, Locomotion, PathFollow};
use crate::ecs::resources::context_requests::{ContextRequest, ContextRequests};
use crate::logic::path_course::{Course, Heading};
use crate::logic::path_walk::{
	climbable_window_across, closed_door_across, creep_towards, over_after_updates, steer_along,
};
use crate::logic::startup::Motion;

type Walker<'a> = (
	Entity,
	&'a mut Position,
	&'a mut Locomotion,
	Option<&'a mut PathGoal>,
	Option<&'a mut PathFollow>,
	Option<&'a WindowClimb>,
	&'a LocalPlayer,
);

/// What one tick of a walk needs besides the walk itself.
struct Tick<'a, 'c> {
	now: u64,
	player: Entity,
	service: &'a mut PathService,
	terrain: &'a Terrain,
	requests: &'a mut ContextRequests,
	commands: &'a mut Commands<'c>,
	climbing: Option<&'a WindowClimb>,
}

/// Takes one tick of every walk. A player whose goal is gone or cancelled has its follow taken away.
pub fn follow_player_routes(
	time: Res<Time>,
	terrain: Res<Terrain>,
	mut service: ResMut<PathService>,
	mut requests: ResMut<ContextRequests>,
	mut commands: Commands,
	mut walkers: Query<Walker<'_>>,
) {
	for (player, position, locomotion, goal, follow, climbing, _) in walkers.iter() {
		let Some(follow) = follow else {
			continue;
		};
		let Some(goal) = goal else {
			commands.remove_one::<PathFollow>(player);
			follow.steer = None;
			continue;
		};
		if !goal.asked || goal.cancelled {
			follow.steer = None;
			goal.steering = false;
			if goal.cancelled {
				commands.remove_one::<PathFollow>(player);
			}
			continue;
		}
		let mut tick = Tick {
			now: time.ticks(),
			player,
			service: &mut service,
			terrain: &terrain,
			requests: &mut requests,
			commands: &mut commands,
			climbing,
		};
		let stage = std::mem::replace(&mut follow.stage, FollowStage::Over);
		follow.stage = next_stage(stage, &mut tick, position, locomotion, goal, follow);
	}
}

/// What one tick does to a walk in the given stage.
fn next_stage(
	stage: FollowStage,
	tick: &mut Tick<'_, '_>,
	position: &mut Position,
	locomotion: &mut Locomotion,
	goal: &mut PathGoal,
	follow: &mut PathFollow,
) -> FollowStage {
	follow.steer = None;
	match stage {
		FollowStage::Waiting(ticket) => match tick.service.take_answer(ticket) {
			None => FollowStage::Waiting(ticket),
			Some(PathAnswer::Found(route)) => {
				walk_on(Course::of_route(&route), tick, position, locomotion, goal, follow)
			}
			Some(PathAnswer::Arrived) => {
				goal.progress = PathProgress::Succeeded;
				FollowStage::Over
			}
			Some(PathAnswer::Failed) => {
				goal.progress = PathProgress::Failed;
				FollowStage::Over
			}
		},
		FollowStage::Walking(course) => walk_on(course, tick, position, locomotion, goal, follow),
		FollowStage::Climbing {
			course,
			started,
			waited,
		} => climb_on(course, started, waited, tick, goal),
		FollowStage::Settling {
			point,
			over_at_tick,
		} => settle(point, over_at_tick, tick.now, position, goal),
		FollowStage::Over => FollowStage::Over,
	}
}

/// The walk's tick on a course: steer along it, or stop at its end.
fn walk_on(
	mut course: Course,
	tick: &mut Tick<'_, '_>,
	position: &mut Position,
	locomotion: &mut Locomotion,
	goal: &mut PathGoal,
	follow: &mut PathFollow,
) -> FollowStage {
	let at = (position.x, position.y);
	if let Some(crossing) = course.crossing_near(at) {
		open_the_door(tick, position, crossing);
	}
	if let Some((crossing, corner)) = course.crossing_at_near_corner(at)
		&& let Some(window) = window_to_climb(tick, position.level, crossing)
	{
		return begin_climb(course, window, corner, tick, position, locomotion, goal, follow);
	}
	match course.head_from(at) {
		Heading::Toward(direction) => {
			if follow.watch.is_stuck_at(at) {
				goal.progress = PathProgress::Failed;
				goal.steering = false;
				return FollowStage::Over;
			}
			follow.steer = Some(steer_along(direction));
			goal.started_moving = goal.steering;
			goal.steering = true;
			goal.length = course.remaining(at);
			FollowStage::Walking(course)
		}
		Heading::Arrived(point) => {
			goal.steering = false;
			goal.length = course.remaining(at);
			let over_at_tick = tick.now + over_after_updates(locomotion.gait);
			// the creep moves the player from here: the speed the gait had is gone
			locomotion.motion = Motion::default();
			settle(point, over_at_tick, tick.now, position, goal)
		}
	}
}

/// The window the walk climbs through at `crossing`, when it is one that can be.
fn window_to_climb(
	tick: &Tick<'_, '_>,
	level: i32,
	crossing: crate::logic::path_course::Crossing,
) -> Option<pz_world::WindowFound> {
	let world = tick.terrain.view();
	climbable_window_across(&*world, level, crossing)
}

/// The player is on the corner before a window of the route: it stands there and is told to climb through. The walk goes on when the climb is over.
// pzr:dev D1171 a walk that crosses a window on its route is climbed through at the corner before the window (measured on the stock for an open window: the walk stopped on that corner and began the climb in the next update); the player is put on the corner when it is within the corner's reach, where the stock's last step reached it
#[allow(clippy::too_many_arguments)]
fn begin_climb(
	course: Course,
	window: pz_world::WindowFound,
	corner: (f64, f64),
	tick: &mut Tick<'_, '_>,
	position: &mut Position,
	locomotion: &mut Locomotion,
	goal: &mut PathGoal,
	follow: &mut PathFollow,
) -> FollowStage {
	position.x = corner.0;
	position.y = corner.1;
	locomotion.motion = Motion::default();
	goal.steering = false;
	follow.watch = Default::default();
	let square = window.site.square;
	tick.commands.insert_one(
		tick.player,
		WindowClimb::new([square.x, square.y, square.z], window.site.index, window.site.north),
	);
	FollowStage::Climbing {
		course,
		started: false,
		waited: 0,
	}
}

/// The most updates a climb may wait to be started by the animation before the walk fails.
const CLIMB_START_UPDATES: u32 = 10;

/// The tick of a walk that climbs: it waits for the animation's climb to start and end, and then walks on.
fn climb_on(
	course: Course,
	started: bool,
	waited: u32,
	tick: &Tick<'_, '_>,
	goal: &mut PathGoal,
) -> FollowStage {
	match (tick.climbing, started) {
		(Some(climb), _) if climb.started => FollowStage::Climbing {
			course,
			started: true,
			waited,
		},
		(Some(_), false) if waited < CLIMB_START_UPDATES => FollowStage::Climbing {
			course,
			started,
			waited: waited + 1,
		},
		(None, true) => FollowStage::Walking(course),
		_ => {
			goal.progress = PathProgress::Failed;
			FollowStage::Over
		}
	}
}

/// PL-P5: a closed door on the route is toggled as the interact key toggles it, in this update.
fn open_the_door(
	tick: &mut Tick<'_, '_>,
	position: &Position,
	crossing: crate::logic::path_course::Crossing,
) {
	let world = tick.terrain.view();
	let Some(door) = closed_door_across(&*world, position.level, crossing) else {
		return;
	};
	tick.requests.0.push(ContextRequest::ToggleDoor {
		player: tick.player,
		square: door.site.square,
		index: door.site.index,
	});
}

/// The tick of a stopped player: it creeps to the exact point, and when the time is up the walk is over.
fn settle(
	point: (f64, f64),
	over_at_tick: u64,
	now: u64,
	position: &mut Position,
	goal: &mut PathGoal,
) -> FollowStage {
	let (x, y) = creep_towards((position.x, position.y), point);
	position.x = x;
	position.y = y;
	goal.length = (point.0 - x).hypot(point.1 - y);
	if now >= over_at_tick {
		goal.progress = PathProgress::Succeeded;
		return FollowStage::Over;
	}
	FollowStage::Settling {
		point,
		over_at_tick,
	}
}
