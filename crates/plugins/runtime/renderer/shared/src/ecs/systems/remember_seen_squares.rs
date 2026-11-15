//! Plan: adds the squares the player can see now to the ones he has seen (`spec/render/vision-darkening.md` VD1, VD3, `lighting-grid.md` LG9), on his level and
//! on the levels next to it (`vision.md` V35, V36).

use std::time::Instant;

use pz_entities::{In, Res, ResMut};

use crate::ecs::handoffs::{Setup, SquareFacts, WindowArea};
use crate::ecs::resources::context::RenderContext;
use crate::ecs::resources::phase_times::PhaseTimes;
use crate::ecs::resources::player_light::PlayerLight;
use crate::ecs::resources::request::RenderRequest;
use crate::ecs::resources::snapshot::Snapshot;
use crate::lighting::just_ahead::squares_just_ahead;
use crate::lighting::{MarkedFor, SeenSquares, is_due_for_marking};
use crate::scene::Facing;
use crate::types::picture_request::{SeenBefore, SeenList};
use crate::world::cutaway::{LEVELS_SEEN_ACROSS, Player, SquareMap};
use crate::world::{Area, build_square_map};

/// The four ways a hidden player turns in a scene that has him look around, in the order he turns (the scene's own facing comes last, as the picture).
const LOOK_AROUND: [Facing; 4] = [Facing::North, Facing::East, Facing::South, Facing::West];

/// VD1: a square is seen from the first picture in which the player can see it, and stays seen. The squares just ahead of him count as can-see
/// when he could see them (LG9). A picture of a world nobody has looked at starts from nothing, then has the player turn through the four
/// directions when its scene says so (the stock's pictures of such scenes were taken after he had).
// The scheduler takes a system's inputs as parameters, so the count follows what the one job reads.
#[allow(clippy::too_many_arguments)]
pub fn remember_seen_squares(
	setup: In<Setup>,
	facts: In<SquareFacts>,
	area: In<WindowArea>,
	snapshot: Res<Snapshot>,
	request: Res<RenderRequest>,
	context: Res<RenderContext>,
	mut light: ResMut<PlayerLight>,
	mut times: ResMut<PhaseTimes>,
) {
	let request = request.current();
	let player = &setup.value().player;
	let listing = match &request.seen_before {
		SeenBefore::Listed(list) => Some(list.as_ref()),
		_ => None,
	};
	if request.seen_before.is_remembered() {
		let world_revision = snapshot
			.handle()
			.read()
			.expect("the host does not change the world while a picture is made")
			.revision()
			.0;
		let standing = standing_of(player, *area.value(), world_revision);
		if !the_marking_is_due(&mut light, standing) {
			times.0.lap("remember seen squares");
			return;
		}
	} else {
		light.marked = None;
		light.marking_waits = false;
	}
	if request.seen_before.is_nothing() || listing.is_some() {
		light.seen.forget_everything();
		if request.shot.looks_around() && request.sight.is_modelled() {
			let world = snapshot
				.handle()
				.read()
				.expect("the host does not change the world while a picture is made");
			let render_world = context.world_of(&*world, request);
			for facing in LOOK_AROUND {
				let looking = Player {
					facing,
					flagged: None,
					..*player
				};
				let map = build_square_map(&render_world, *area.value(), &looking, &*request.sight);
				mark_what_he_can_see(&mut light.seen, &map, &looking, listing);
				mark_the_squares_just_ahead(&mut light.seen, &map, &looking, listing);
			}
		}
	}
	mark_what_he_can_see(&mut light.seen, facts.value(), player, listing);
	mark_the_squares_just_ahead(&mut light.seen, facts.value(), player, listing);
	if let Some(list) = listing {
		mark_what_the_listing_says(&mut light.seen, list);
	}
	times.0.lap("remember seen squares");
}

/// Where the player stands for a marking over `area` in the world of `world_revision`.
fn standing_of(
	player: &Player,
	area: Area,
	world_revision: u64,
) -> MarkedFor {
	MarkedFor {
		// a played game's flags are those of the renewal's view, which stands as long as the renewal does: the player's own place changes every frame
		position: player.flagged.map_or((player.x, player.y), |view| view.position),
		level: player.level,
		facing: player.facing,
		flagged: player.flagged,
		world_revision,
		area,
	}
}

/// Whether the squares the player can see are to be added to the memory now, and if so, notes that they were. A client's memory is marked again
/// only when the player stands otherwise (and one renewal of the light has passed) or the picture looks at squares the last marking did not.
fn the_marking_is_due(
	light: &mut PlayerLight,
	standing: MarkedFor,
) -> bool {
	let now = Instant::now();
	// pzr:opt D238 the seen squares are marked again only when the player's place, facing, level or the world changed (one renewal of lightFPS apart, for a host that gives the rate) or the picture's area grew; the same standing marks the same squares (render_scene and the 342-shot gate byte equal, unit tests)
	// a played game's flags are renewed by the simulation's own timer, so a renewal is not waited for again here
	let pacing = light.rate_is_given.then_some(light.rate).filter(|_| standing.flagged.is_none());
	let due = is_due_for_marking(light.marked, &standing, now, pacing);
	light.marking_waits =
		!due && light.marked.is_some_and(|(marked, _)| !marked.stands_as(&standing));
	if due {
		let last = light.marked.map(|(marked, _)| marked);
		light.marked = Some((MarkedFor::after_marking(last, standing), now));
	}
	due
}

/// The squares a recorded game listed are seen as it says (the picture of a recorded game's scene is compared with its own memory); the
/// squares it did not list are seen as the vision rules say.
fn mark_what_the_listing_says(
	seen: &mut SeenSquares,
	list: &SeenList,
) {
	for &(x, y, level) in &list.seen {
		seen.mark(x, y, level);
	}
}

/// Whether the rules may mark the square: the recorded listing, when there is one, decides the squares it lists.
fn rules_decide(
	listing: Option<&SeenList>,
	place: (i32, i32, i32),
) -> bool {
	listing.is_none_or(|list| !list.listed.contains(&place))
}

fn mark_what_he_can_see(
	seen: &mut SeenSquares,
	map: &SquareMap,
	player: &Player,
	listing: Option<&SeenList>,
) {
	let levels = player.level - LEVELS_SEEN_ACROSS..=player.level + LEVELS_SEEN_ACROSS;
	for (x, y, level) in levels.flat_map(|level| map.places_on(level)) {
		if map.can_see(x, y, level) && rules_decide(listing, (x, y, level)) {
			seen.mark(x, y, level);
		}
	}
}

fn mark_the_squares_just_ahead(
	seen: &mut SeenSquares,
	map: &SquareMap,
	player: &Player,
	listing: Option<&SeenList>,
) {
	let (own_x, own_y, level) = player.square();
	for (dx, dy) in squares_just_ahead(player.facing) {
		let (x, y) = (own_x + dx, own_y + dy);
		if map.could_see(x, y, level) && rules_decide(listing, (x, y, level)) {
			seen.mark(x, y, level);
		}
	}
}

#[cfg(test)]
mod tests {
	use std::path::Path;

	use pz_world::FlatWorld;
	use pz_world::fake::{FlatObject, flat_catalog};

	use super::*;
	use crate::world::{Area, ModelledSight, RenderTables, RenderWorld, build_square_map};

	/// A field of 21 by 21 squares with a roof of solid floor on level 1 over x 8 to 12 and y 8 to 12.
	fn field_with_a_roof() -> FlatWorld {
		let mut world = FlatWorld::new(flat_catalog(&[
			("grass_0", &[], &[]),
			("roof_0", &["solidfloor"], &[]),
		]));
		for y in 0..21 {
			for x in 0..21 {
				world = world.with_square((x, y, 0), &[FlatObject::plain("grass_0")]);
			}
		}
		for y in 8..13 {
			for x in 8..13 {
				world = world.with_square((x, y, 1), &[FlatObject::plain("roof_0")]);
			}
		}
		world
	}

	#[test]
	fn v36_a_player_on_a_roof_remembers_the_ground_he_saw_below_and_not_the_ground_under_him() {
		let world = field_with_a_roof();
		let tables = RenderTables::open(Path::new("/nonexistent-install"));
		let render_world = RenderWorld::new(&world, &tables);
		let player = Player {
			x: 10.5,
			y: 10.5,
			level: 1,
			facing: Facing::North,
			flagged: None,
		};
		let area = Area {
			low: (0, 0),
			high: (21, 21),
		};
		let map = build_square_map(&render_world, area, &player, &ModelledSight);
		let mut seen = SeenSquares::default();
		mark_what_he_can_see(&mut seen, &map, &player, None);
		assert!(seen.is_seen(10, 10, 1), "the roof under his feet");
		assert!(seen.is_seen(10, 2, 0), "the ground to the north, in front of him");
		assert!(!seen.is_seen(10, 19, 0), "the ground behind him is outside the cone");
		assert!(!seen.is_seen(10, 11, 0), "the ground under the roof is hidden by it");
	}

	/// Marking again at one place over one area adds nothing: the seen squares, and the version the light's cache compares, are as after the first time.
	#[test]
	fn marking_twice_at_one_place_and_area_gives_the_seen_set_of_marking_once() {
		let world = field_with_a_roof();
		let tables = RenderTables::open(Path::new("/nonexistent-install"));
		let render_world = RenderWorld::new(&world, &tables);
		let player = Player {
			x: 10.5,
			y: 10.5,
			level: 1,
			facing: Facing::North,
			flagged: None,
		};
		let area = Area {
			low: (0, 0),
			high: (21, 21),
		};
		let map = build_square_map(&render_world, area, &player, &ModelledSight);
		let mut once = SeenSquares::default();
		mark_what_he_can_see(&mut once, &map, &player, None);
		let mut twice = once.clone();
		mark_what_he_can_see(&mut twice, &map, &player, None);
		assert!(once.version() > 0, "something was seen");
		assert_eq!(twice.version(), once.version());
	}

	fn standing_at(x: f64) -> MarkedFor {
		standing_of(
			&Player {
				x,
				y: 10.5,
				level: 0,
				facing: Facing::South,
				flagged: None,
			},
			Area {
				low: (0, 0),
				high: (30, 30),
			},
			1,
		)
	}

	/// A host that gives no rate marks a player who stands otherwise at every picture, and never leaves a marking waiting.
	#[test]
	fn a_host_without_a_rate_marks_every_picture_of_a_player_who_moved() {
		let mut light = PlayerLight::default();
		assert!(the_marking_is_due(&mut light, standing_at(10.5)));
		assert!(the_marking_is_due(&mut light, standing_at(10.6)));
		assert!(!light.marking_waits);
	}

	/// A client's pictures mark the first time, not again at the same place, again when the area grows, and after a move only once the memory
	/// has waited (the waiting is told, so the host draws the camera again).
	#[test]
	fn a_standing_player_is_marked_once_and_a_moved_one_waits_for_the_next_renewal() {
		let mut light = PlayerLight {
			rate_is_given: true,
			..PlayerLight::default()
		};
		assert!(the_marking_is_due(&mut light, standing_at(10.5)), "the first picture");
		assert!(!the_marking_is_due(&mut light, standing_at(10.5)), "the same place again");
		assert!(!light.marking_waits);
		let mut wider = standing_at(10.5);
		wider.area = Area {
			low: (-5, -5),
			high: (35, 35),
		};
		assert!(the_marking_is_due(&mut light, wider), "a zoom out looks at more squares");
		assert!(!the_marking_is_due(&mut light, standing_at(10.6)), "a step, within one renewal");
		assert!(light.marking_waits, "the host is to draw this camera again");
	}
}
