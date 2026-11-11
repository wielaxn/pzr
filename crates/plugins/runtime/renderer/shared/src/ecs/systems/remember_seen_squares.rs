//! Plan: adds the squares the player can see now to the ones he has seen (`spec/render/vision-darkening.md` VD1, `lighting-grid.md` LG9).

use pz_entities::{In, Res, ResMut};

use crate::ecs::handoffs::{Setup, SquareFacts, WindowArea};
use crate::ecs::resources::context::RenderContext;
use crate::ecs::resources::phase_times::PhaseTimes;
use crate::ecs::resources::player_light::PlayerLight;
use crate::ecs::resources::request::RenderRequest;
use crate::ecs::resources::snapshot::Snapshot;
use crate::lighting::SeenSquares;
use crate::lighting::just_ahead::squares_just_ahead;
use crate::scene::Facing;
use crate::types::picture_request::{SeenBefore, SeenList};
use crate::world::build_square_map;
use crate::world::cutaway::{Player, SquareMap};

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
	for (x, y, level) in map.places_on(player.level) {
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
