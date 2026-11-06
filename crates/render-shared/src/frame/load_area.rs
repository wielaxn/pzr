//! Which part of the world a picture needs loaded.
//!
//! Reading the world never loads it (`WorldView`); whoever owns the world (the harness, the client) asks the view what a picture
//! needs, loads it with `WorldLoad::ensure_area`, and then draws.

use std::collections::BTreeSet;

use pz_world::{SquareArea, SquarePos};

use super::build::HIGHEST_DRAWN_LEVEL;
use super::cutaway_plan::{CHUNK_SQUARES, area_of_window, player_of};
use super::region::tiles_in_window;
use crate::projection::Camera;
use crate::scene::Shot;
use crate::world::Area;

/// The areas of the world the picture of `shot` reads, one per chunk, in ascending chunk row (y), then chunk column (x): the one
/// fixed order chunks are made in, so the plant pictures of spring and autumn (quirk Q065) do not depend on which builder asked
/// first.
pub fn areas_to_load(shot: &Shot, camera: &Camera) -> Vec<SquareArea> {
	let chunks: BTreeSet<(i32, i32)> = squares_read(shot, camera)
		.into_iter()
		.map(|(x, y)| {
			let (chunk_x, chunk_y) = SquarePos::new(x, y, 0).chunk();
			(chunk_y, chunk_x)
		})
		.collect();
	chunks
		.into_iter()
		.map(|(chunk_y, chunk_x)| {
			SquareArea::new(
				(chunk_x * CHUNK_SQUARES, chunk_y * CHUNK_SQUARES),
				((chunk_x + 1) * CHUNK_SQUARES, (chunk_y + 1) * CHUNK_SQUARES),
			)
		})
		.collect()
}

/// Every square the frame builders and the squares file read.
fn squares_read(shot: &Shot, camera: &Camera) -> Vec<(i32, i32)> {
	let mut squares = cutaway_squares(shot, camera);
	let world_camera = camera.world_picture();
	let level_start = shot.settings.z.min(0);
	for level in level_start..=HIGHEST_DRAWN_LEVEL {
		squares.extend(
			tiles_in_window(&world_camera, level)
				.into_iter()
				.map(|(x, y, _)| (x, y)),
		);
	}
	squares.extend(listed_squares(shot));
	squares
}

/// The squares the cut-away map probes: every eighth square of its area, x outer, so one square per chunk it reaches.
fn cutaway_squares(shot: &Shot, camera: &Camera) -> Vec<(i32, i32)> {
	let area = area_of_window(camera, player_of(shot).level).read_for_cutaway();
	probe_squares(area)
}

fn probe_squares(area: Area) -> Vec<(i32, i32)> {
	let mut squares = Vec::new();
	for x in (area.low.0..area.high.0).step_by(CHUNK_SQUARES as usize) {
		for y in (area.low.1..area.high.1).step_by(CHUNK_SQUARES as usize) {
			squares.push((x, y));
		}
	}
	squares
}

/// The squares around the player that the squares file lists (`vis` request), x outer.
fn listed_squares(shot: &Shot) -> Vec<(i32, i32)> {
	let Some(vis) = shot.vis else {
		return Vec::new();
	};
	let s = &shot.settings;
	let levels = (vis.lowest_level..=vis.highest_level).count();
	let mut squares = Vec::new();
	for _ in 0..levels {
		for dx in -vis.radius..=vis.radius {
			for dy in -vis.radius..=vis.radius {
				squares.push((s.x + dx, s.y + dy));
			}
		}
	}
	squares
}
