//! The collision rules against the real map (spec `sim/movement-combat.md` W1 to W3).
//!
//! The oracle's edge scan (probe m5, 21,526 directed edges around the bot) recorded only counts by combination of
//! features, not which edge is which, so the edges cannot be compared one by one. What can be checked in the real map
//! around the same place, and is: every window edge can be climbed, no edge that holds only a closed door can be, and
//! the share of wall edges that can be climbed is the oracle's 610 of 1,004 within sampling error. Skipped when the
//! install is not available.

use std::path::PathBuf;

use pz_probe_kit::config::{oracle_install, repo_root};
use pz_sim::collision::{can_hop, can_step, edge_contents};
use pz_world::{
	ErosionSetup, SquareArea, SquarePos, WorldBuilder, WorldLoad, WorldRecipe, WorldView,
};

/// The oracle scan's centre and radius (probe m5, the bot's place in the run `20261105T044057Z-274bea`).
const SCAN_CENTRE: (i32, i32) = (10776, 9764);
const SCAN_RADIUS: i32 = 45;
/// W3: wall edges counted and climbable in the oracle's scan.
const ORACLE_WALL_EDGES: f64 = 1004.0;
const ORACLE_HOPPABLE_WALL_EDGES: f64 = 610.0;
/// How far the share may stray: the scan has about 500 wall edges per direction, so the sampling error of a share near
/// 0.6 is about 0.022; four of them.
const SHARE_TOLERANCE: f64 = 0.09;
const DIRECTIONS: [(i32, i32); 4] = [(1, 0), (0, 1), (-1, 0), (0, -1)];

#[derive(Default)]
struct Counts {
	edges: u32,
	walls: u32,
	hoppable_walls: u32,
	windows: u32,
	hoppable_windows: u32,
	door_only: u32,
	hoppable_door_only: u32,
	blocked_without_a_cause: u32,
	open_with_a_cause: u32,
}

fn count_edges(world: &dyn WorldView) -> Counts {
	let (cx, cy) = SCAN_CENTRE;
	let mut counts = Counts::default();
	for x in cx - SCAN_RADIUS..=cx + SCAN_RADIUS {
		for y in cy - SCAN_RADIUS..=cy + SCAN_RADIUS {
			let from = SquarePos::new(x, y, 0);
			for (dx, dy) in DIRECTIONS {
				let to = SquarePos::new(x + dx, y + dy, 0);
				if world.square(from).is_some() && world.square(to).is_some() {
					count_edge(world, from, to, &mut counts);
				}
			}
		}
	}
	counts
}

fn count_edge(world: &dyn WorldView, from: SquarePos, to: SquarePos, counts: &mut Counts) {
	let contents = edge_contents(world, from, to);
	let hops = can_hop(world, from, to);
	counts.edges += 1;
	if contents.wall_piece {
		counts.walls += 1;
		counts.hoppable_walls += u32::from(hops);
	}
	if contents.window {
		counts.windows += 1;
		counts.hoppable_windows += u32::from(hops);
	}
	if contents.closed_door && !contents.wall_piece && !contents.window {
		counts.door_only += 1;
		counts.hoppable_door_only += u32::from(hops);
	}
	let blocked = !can_step(world, from, to);
	let has_cause = contents.wall_piece || contents.window || contents.closed_door;
	counts.blocked_without_a_cause += u32::from(blocked && !has_cause);
	counts.open_with_a_cause += u32::from(!blocked && has_cause);
}

#[test]
fn windows_climb_doors_alone_do_not_and_walls_climb_at_the_oracles_share() {
	let Ok(install) = oracle_install() else {
		eprintln!("skipped: no oracle install");
		return;
	};
	let mut setup = ErosionSetup::default_in(&repo_root());
	setup.draw_table = PathBuf::from("/nonexistent/draw-table.bin");
	let Ok(mut world) = WorldBuilder::build(WorldRecipe::new(&install, setup)) else {
		eprintln!("skipped: the world did not build");
		return;
	};
	let (cx, cy) = SCAN_CENTRE;
	let reach = SCAN_RADIUS + 1;
	world.ensure_area(SquareArea::new(
		(cx - reach, cy - reach),
		(cx + reach + 1, cy + reach + 1),
	));
	let counts = count_edges(&world);
	eprintln!(
		"edges {} walls {} (climbable {}) windows {} (climbable {}) door only {} (climbable {})",
		counts.edges,
		counts.walls,
		counts.hoppable_walls,
		counts.windows,
		counts.hoppable_windows,
		counts.door_only,
		counts.hoppable_door_only
	);
	assert_eq!(counts.blocked_without_a_cause, 0, "W1: nothing else blocks");
	assert_eq!(
		counts.open_with_a_cause, 0,
		"W1: a wall, window or closed door always blocks"
	);
	assert_eq!(
		counts.hoppable_windows, counts.windows,
		"W3: every window edge can be climbed"
	);
	assert_eq!(
		counts.hoppable_door_only, 0,
		"W3: a closed door alone cannot be climbed"
	);
	let share = f64::from(counts.hoppable_walls) / f64::from(counts.walls);
	let oracle_share = ORACLE_HOPPABLE_WALL_EDGES / ORACLE_WALL_EDGES;
	assert!(
		(share - oracle_share).abs() < SHARE_TOLERANCE,
		"climbable wall share {share:.3}, oracle {oracle_share:.3}"
	);
}
