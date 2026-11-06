//! The object lists of the squares around the player (a pzr extension next to the sidecar, `<stem>.squares.json`):
//! for every square of the scene's `vis` request that exists, the sprites of its objects in list order. It lets a
//! harness check the world the renderer built against the stock visibility listing without needing the stock's
//! light and flags.

use serde_json::{Value, json};

use crate::frame::CutawayPlan;
use crate::scene::Shot;
use crate::world::RenderWorld;

/// The format tag of the squares file.
pub const SQUARES_FORMAT: &str = "pzr-squares/1";
/// Attached sprites follow their object's shown sprite, joined with this character.
const ATTACHED_JOIN: &str = "+";
const OBJECT_JOIN: &str = "|";

/// The squares file of a shot, `None` when the scene has no `vis` request.
pub fn squares_json(shot: &Shot, world: &RenderWorld<'_>, plan: &CutawayPlan) -> Option<Value> {
	let vis = shot.vis?;
	let s = &shot.settings;
	let mut rows = Vec::new();
	let mut lifts = Vec::new();
	let mut cuts = Vec::new();
	for z in vis.lowest_level..=vis.highest_level {
		for dx in -vis.radius..=vis.radius {
			for dy in -vis.radius..=vis.radius {
				let (x, y) = (s.x + dx, s.y + dy);
				if let Some(square) = world.square_at(x, y, z) {
					rows.push(json!([x, y, z, object_text(&square)]));
					lifts.push(json!([x, y, z, lift_text(&square)]));
					cuts.push(cut_row(world, (x, y, z), plan));
				}
			}
		}
	}
	Some(json!({
		"format": SQUARES_FORMAT,
		"scene": shot.shot_name,
		"fields": ["x", "y", "z", "objects"],
		"squares": rows,
		"lift_fields": ["x", "y", "z", "height_offsets"],
		"lifts": lifts,
		"cut_fields": ["x", "y", "z", "cutflag", "sight", "room_id", "building_x", "building_y", "building_w", "building_h"],
		"cuts": cuts,
	}))
}

/// The height offset of each object of the square (objects.md P2), in list order, joined like the object text.
fn lift_text(square: &crate::world::SquareContents) -> String {
	square
		.objects
		.iter()
		.map(|o| o.lift_units.to_string())
		.collect::<Vec<_>>()
		.join(OBJECT_JOIN)
}

fn object_text(square: &crate::world::SquareContents) -> String {
	square
		.objects
		.iter()
		.map(|o| {
			std::iter::once(o.shown.as_str())
				.chain(o.attached.iter().map(String::as_str))
				.collect::<Vec<_>>()
				.join(ATTACHED_JOIN)
		})
		.collect::<Vec<_>>()
		.join(OBJECT_JOIN)
}

/// One row of the cut listing: the flag and the square's room (its id, -1 for none) and building rectangle (-1 for none).
fn cut_row(world: &RenderWorld<'_>, (x, y, z): (i32, i32, i32), plan: &CutawayPlan) -> Value {
	let facts = world
		.world_square(x, y, z)
		.map(|s| s.facts)
		.unwrap_or_default();
	let (bx, by, bw, bh) = facts.building.unwrap_or((-1, -1, -1, -1));
	let sight = i32::from(plan.squares.can_see(x, y, z)) * 2
		+ i32::from(plan.squares.could_see(x, y, z)) * 4;
	json!([
		x,
		y,
		z,
		plan.flags.of(x, y, z),
		sight,
		facts.room.unwrap_or(-1),
		bx,
		by,
		bw,
		bh
	])
}

/// The squares of the player's level the player could see and can see, as `check_vision.py --ours` reads them (`<shot>.sight.json`).
pub fn sight_json(shot: &Shot, plan: &CutawayPlan) -> Value {
	let level = shot.settings.z;
	let listed = |wanted: &dyn Fn(i32, i32, i32) -> bool| -> Vec<Value> {
		let mut places: Vec<_> = plan
			.squares
			.places_on(level)
			.filter(|&(x, y, z)| wanted(x, y, z))
			.collect();
		places.sort_unstable();
		places
			.into_iter()
			.map(|(x, y, z)| json!([x, y, z]))
			.collect()
	};
	json!({
		"could_see": listed(&|x, y, z| plan.squares.could_see(x, y, z)),
		"can_see": listed(&|x, y, z| plan.squares.can_see(x, y, z)),
	})
}
