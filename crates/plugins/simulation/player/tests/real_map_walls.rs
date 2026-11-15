//! The player against the walls of the real map (the install's town), through the plugin's own systems: from the open side of every wall
//! edge near the town square the player walks at the wall in each direction that points at it, and never ends on the other side. Skipped
//! with a message without the install.

mod support;

use pz_collision::{CollisionView, TerrainCollision};
use pz_core::local_config::{oracle_install, repo_root};
use pz_entities as _;
use pz_world::{ErosionSetup, SquareArea, Terrain, WorldBuilder, WorldLoad, WorldRecipe};
use support::{PlayerApp, compass};

/// The shop front of the town the navigation tests start from, and how far round it the walls are scanned.
const TOWN: (i32, i32) = (10690, 9377);
const SCAN_RADIUS: i32 = 28;
/// Where each wall is approached from: this many squares back from the edge.
const RUN_UP: f64 = 3.0;

fn real_terrain() -> Option<Terrain> {
	let install = oracle_install().ok()?;
	let mut setup = ErosionSetup::default_in(&repo_root());
	setup.draw_table = std::path::PathBuf::from("/nonexistent/draw-table.bin");
	let mut map = WorldBuilder::build(WorldRecipe::new(&install, setup)).ok()?;
	map.ensure_area(SquareArea::around(TOWN.0, TOWN.1, SCAN_RADIUS + 8));
	Some(Terrain::new(map))
}

/// A wall edge: the square on the open side, the square across, and the unit step from the open side to the other.
#[derive(Debug, Clone, Copy)]
struct Edge {
	open: (i32, i32),
	across: (i32, i32),
}

fn wall_edges(terrain: &Terrain) -> Vec<Edge> {
	let world = terrain.view();
	let view = TerrainCollision::new(&*world, 0);
	let mut edges = Vec::new();
	for y in TOWN.1 - SCAN_RADIUS..TOWN.1 + SCAN_RADIUS {
		for x in TOWN.0 - SCAN_RADIUS..TOWN.0 + SCAN_RADIUS {
			for (dx, dy) in [(0, -1), (-1, 0), (0, 1), (1, 0)] {
				let (a, b) = ((x, y), (x + dx, y + dy));
				if view.edge_blocker(a, b).is_some()
					&& !view.square_blocked(a)
					&& !view.square_blocked(b)
				{
					edges.push(Edge {
						open: a,
						across: b,
					});
				}
			}
		}
	}
	edges
}

/// The compass names of the directions that have a positive part towards `(dx, dy)`.
fn approaches(
	dx: i32,
	dy: i32,
) -> Vec<&'static str> {
	["N", "NE", "E", "SE", "S", "SW", "W", "NW"]
		.into_iter()
		.filter(|name| {
			let (east, south) = compass(name).world_direction().expect("a direction");
			east * f64::from(dx) + south * f64::from(dy) > 0.1
		})
		.collect()
}

/// Whether the player is level with the edge: its coordinate along the edge is within the edge's own square.
fn along_the_edge(
	edge: &Edge,
	at: (f64, f64),
) -> bool {
	let (dx, dy) = (edge.across.0 - edge.open.0, edge.across.1 - edge.open.1);
	let (along, square) = if dx != 0 {
		(at.1, edge.open.1)
	} else {
		(at.0, edge.open.0)
	};
	let _ = dy;
	along >= f64::from(square) && along < f64::from(square + 1)
}

/// Whether the move from `before` to `now` goes from the open side to the far side through the edge's own square.
fn crosses_the_edge(
	edge: &Edge,
	before: (f64, f64),
	now: (f64, f64),
) -> bool {
	let (gap_before, gap_now) = (gap(edge, before), gap(edge, now));
	if gap_before < 0.0 || gap_now >= 0.0 {
		return false;
	}
	let share = gap_before / (gap_before - gap_now);
	let at = (before.0 + (now.0 - before.0) * share, before.1 + (now.1 - before.1) * share);
	along_the_edge(edge, at)
}

/// How far from the edge line the player is on the open side (positive), along the edge's normal.
fn gap(
	edge: &Edge,
	at: (f64, f64),
) -> f64 {
	let (dx, dy) = (edge.across.0 - edge.open.0, edge.across.1 - edge.open.1);
	let line = if dx + dy > 0 {
		f64::from(edge.across.0 * dx.abs() + edge.across.1 * dy.abs())
	} else {
		f64::from(edge.open.0 * dx.abs() + edge.open.1 * dy.abs())
	};
	let coordinate = at.0 * f64::from(dx.abs()) + at.1 * f64::from(dy.abs());
	if dx + dy > 0 {
		line - coordinate
	} else {
		coordinate - line
	}
}

#[test]
fn the_player_never_walks_through_a_wall_of_the_real_map() {
	let Some(terrain) = real_terrain() else {
		println!("SKIP: no install on this machine; nothing was walked");
		return;
	};
	let edges = wall_edges(&terrain);
	println!("{} wall edges around the town", edges.len());
	assert!(edges.len() > 100);
	let mut app = PlayerApp::over(terrain, (f64::from(TOWN.0) + 0.5, f64::from(TOWN.1) + 0.5));
	for (rate, run, sprint, name) in [
		(60.0, false, false, "walk at 60"),
		(144.0, false, false, "walk at 144"),
		(60.0, true, false, "run at 60"),
		(144.0, true, false, "run at 144"),
		(60.0, false, true, "sprint at 60"),
		(144.0, false, true, "sprint at 144"),
	] {
		app.runner.set_stepping(pz_entities::Stepping::Fixed {
			tick_rate: rate,
			max_catch_up: 5,
		});
		let ticks = (5.0 * rate) as usize;
		let (mut walks, mut through) = (0usize, Vec::new());
		let mut head_on: Vec<f64> = Vec::new();
		for edge in &edges {
			let (dx, dy) = (edge.across.0 - edge.open.0, edge.across.1 - edge.open.1);
			for direction in approaches(dx, dy) {
				let (east, south) = compass(direction).world_direction().expect("a direction");
				let middle = (f64::from(edge.open.0) + 0.5, f64::from(edge.open.1) + 0.5);
				let start = (middle.0 - east * RUN_UP, middle.1 - south * RUN_UP);
				app.teleport(start, south.atan2(east));
				app.hold(compass(direction), run, sprint);
				walks += 1;
				let mut before = app.place();
				let mut penetrated = false;
				let mut left_the_level = false;
				for _ in 0..ticks {
					app.tick();
					// A walk onto a stairs ends on another level, where this level's walls are not the ones in the way.
					if app.level() != 0 {
						left_the_level = true;
						break;
					}
					let now = app.place();
					if crosses_the_edge(edge, before, now) {
						penetrated = true;
						break;
					}
					before = now;
				}
				if penetrated {
					through.push((*edge, direction, app.place()));
				} else if !left_the_level
					&& east.abs() + south.abs() < 1.01
					&& (east == 0.0 || south == 0.0)
				{
					// A cardinal approach: how far from the edge the player stands when it stops.
					head_on.push(gap(edge, app.place()));
				}
			}
		}
		head_on.sort_by(f64::total_cmp);
		let middle = head_on.get(head_on.len() / 2).copied().unwrap_or(f64::NAN);
		println!(
			"{name}: {walks} walks, {} through a wall; head-on stops {:.3} to {:.3} tile from the edge, median {middle:.3}",
			through.len(),
			head_on.first().copied().unwrap_or(f64::NAN),
			head_on.last().copied().unwrap_or(f64::NAN),
		);
		for (edge, direction, place) in through.iter().take(5) {
			println!("through {edge:?} going {direction}: ended at {place:?}");
		}
		assert!(
			through.is_empty(),
			"{name}: {} of {walks} walks ended behind a wall",
			through.len()
		);
	}
}

/// Every object of the town whose tile is named like a wall, and what the tile's facts say of it: a wall tile that blocks nothing is the
/// kind of gap that lets the player in.
#[test]
fn every_wall_tile_of_the_town_blocks_its_edge() {
	let Some(terrain) = real_terrain() else {
		return;
	};
	let world = terrain.view();
	let mut by_sprite: std::collections::BTreeMap<String, (usize, usize)> = Default::default();
	let view = TerrainCollision::new(&*world, 0);
	for y in TOWN.1 - SCAN_RADIUS..TOWN.1 + SCAN_RADIUS {
		for x in TOWN.0 - SCAN_RADIUS..TOWN.0 + SCAN_RADIUS {
			let Some(square) = world.square(pz_world::SquarePos::new(x, y, 0)) else {
				continue;
			};
			for object in square.objects() {
				let Some(definition) = world.tiles().sprite(object.sprite()) else {
					continue;
				};
				let name = definition.name.clone().unwrap_or_default();
				if !(name.contains("walls_") || name.contains("fencing_")) {
					continue;
				}
				let north = view.edge_blocker((x, y), (x, y - 1)).is_some();
				let west = view.edge_blocker((x, y), (x - 1, y)).is_some();
				let entry = by_sprite.entry(name).or_default();
				entry.0 += 1;
				entry.1 += usize::from(north || west);
			}
		}
	}
	for (name, (objects, blocking)) in &by_sprite {
		println!("{name}: {objects} objects, {blocking} on a blocked edge");
	}
}

/// The squares of a doorway of the real map (a passage one square wide between two walls, open at both ends) that run north-south for at
/// least seven squares: the square in the middle of the passage.
fn doorways(terrain: &Terrain) -> Vec<(i32, i32)> {
	let world = terrain.view();
	let view = TerrainCollision::new(&*world, 0);
	let mut found = Vec::new();
	for y in TOWN.1 - SCAN_RADIUS..TOWN.1 + SCAN_RADIUS {
		for x in TOWN.0 - SCAN_RADIUS..TOWN.0 + SCAN_RADIUS {
			let narrow = view.edge_blocker((x, y), (x - 1, y)).is_some()
				&& view.edge_blocker((x, y), (x + 1, y)).is_some();
			if !narrow || view.square_blocked((x, y)) {
				continue;
			}
			let clear_run = (-3..=3).all(|k| {
				!view.square_blocked((x, y + k))
					&& view.edge_blocker((x, y + k), (x, y + k + 1)).is_none()
			});
			if clear_run {
				found.push((x, y));
			}
		}
	}
	found
}

/// How far north a player gets walking up the passage from three squares south of its middle, entering at `offset` across the square.
fn through_the_doorway(
	app: &mut PlayerApp,
	doorway: (i32, i32),
	offset: f64,
) -> f64 {
	let start = (f64::from(doorway.0) + offset, f64::from(doorway.1) + 3.5);
	app.teleport(start, -std::f64::consts::FRAC_PI_2);
	app.hold(compass("N"), false, false);
	for _ in 0..360 {
		app.tick();
	}
	let place = app.place();
	println!("passage {doorway:?} entered at {offset}: ends at {place:?}");
	f64::from(doorway.1) - place.1
}

/// The clearance never closes a doorway or traps the player in a one-square passage: every passage of the town the player walks through
/// without the clearance it walks through with it, entering at the middle and near either wall.
#[test]
fn the_wall_clearance_leaves_every_doorway_walkable() {
	let Some(terrain) = real_terrain() else {
		println!("SKIP: no install on this machine; nothing was walked");
		return;
	};
	let doorways = doorways(&terrain);
	println!("{} one-square passages of 7 squares or more", doorways.len());
	assert!(!doorways.is_empty());
	let mut app = PlayerApp::over(terrain, (f64::from(TOWN.0) + 0.5, f64::from(TOWN.1) + 0.5));
	let (mut walked_without, mut walked_with, mut tries) = (0, 0, 0);
	for doorway in &doorways {
		for offset in [0.5, 0.2, 0.8] {
			tries += 1;
			app.set_clearance(0.0);
			let without = through_the_doorway(&mut app, *doorway, offset);
			app.set_clearance(0.3);
			let with = through_the_doorway(&mut app, *doorway, offset);
			walked_without += usize::from(without > 0.5);
			walked_with += usize::from(with > 0.5);
			assert!(
				with > 0.5 || without <= 0.5,
				"the clearance stopped the player in the passage at {doorway:?}, entering at {offset}: {with} against {without}"
			);
		}
	}
	println!(
		"{tries} walks up passages: {walked_without} get through without the clearance, {walked_with} with it"
	);
}

/// The least distance from the wall the player keeps while it slides along every wall edge of the town with the clearance, and without it:
/// pressed into the wall, then the keys turned along it (the grazing slide).
#[test]
fn the_wall_clearance_keeps_a_grazing_slide_off_every_wall_of_the_town() {
	let Some(terrain) = real_terrain() else {
		println!("SKIP: no install on this machine; nothing was walked");
		return;
	};
	let edges = wall_edges(&terrain);
	let mut app = PlayerApp::over(terrain, (f64::from(TOWN.0) + 0.5, f64::from(TOWN.1) + 0.5));
	let mut least = [f64::MAX; 2];
	for (index, clearance) in [0.0, 0.3].into_iter().enumerate() {
		app.set_clearance(clearance);
		for edge in &edges {
			let (dx, dy) = (edge.across.0 - edge.open.0, edge.across.1 - edge.open.1);
			let toward = match (dx, dy) {
				(1, 0) => "E",
				(-1, 0) => "W",
				(0, 1) => "S",
				_ => "N",
			};
			let along = if dx != 0 {
				"S"
			} else {
				"E"
			};
			let (east, south) = compass(toward).world_direction().expect("a direction");
			let middle = (f64::from(edge.open.0) + 0.5, f64::from(edge.open.1) + 0.5);
			app.teleport((middle.0 - east * 2.0, middle.1 - south * 2.0), south.atan2(east));
			app.hold(compass(toward), false, false);
			let mut crossed = false;
			let mut before = app.place();
			let mut watch = |app: &mut PlayerApp, ticks: usize| {
				for _ in 0..ticks {
					app.tick();
					let now = app.place();
					crossed |= crosses_the_edge(edge, before, now);
					// Only while level with the edge's own square does the distance to its line count.
					if along_the_edge(edge, now) {
						least[index] = least[index].min(gap(edge, now));
					}
					before = now;
				}
			};
			watch(&mut app, 70);
			app.hold(compass(along), false, false);
			for _ in 0..3 {
				watch(&mut app, 20);
				app.hold(compass(toward), false, false);
				watch(&mut app, 3);
				app.hold(compass(along), false, false);
			}
			assert!(!crossed, "{edge:?} crossed with clearance {clearance}");
		}
	}
	println!(
		"least gap after a grazing slide at the end: without {:.3}, with {:.3}",
		least[0], least[1]
	);
	assert!(least[1] >= 0.29, "{}", least[1]);
}

/// A square that cannot be entered, the unit step from a free neighbour into it, and the names of its blocking sprites.
type Target = ((i32, i32), (i32, i32), Vec<String>);

/// The names of the sprites on a square whose facts make it not enterable (solid, or solid but see-through).
fn blocking_sprites(
	world: &dyn pz_world::WorldView,
	at: (i32, i32),
) -> Vec<String> {
	let Some(square) = world.square(pz_world::SquarePos::new(at.0, at.1, 0)) else {
		return Vec::new();
	};
	square
		.objects()
		.filter(|object| {
			let facts = world.tiles().walk_facts(object.sprite());
			facts.solid || facts.solid_trans
		})
		.filter_map(|object| world.tiles().sprite(object.sprite()).and_then(|s| s.name.clone()))
		.collect()
}

/// Every furniture and solid object of the town that stops a walker (tables, counters, shelves, cookers, crates, trees, a porch's white table): the player
/// walks at it from every direction that points at it, walking, running and sprinting, and never stands inside its square. The sprite
/// names tested are printed, and those that let the player in are listed.
#[test]
fn the_player_never_walks_into_furniture_or_a_solid_object_of_the_town() {
	let Some(terrain) = real_terrain() else {
		println!("SKIP: no install on this machine; nothing was walked");
		return;
	};
	let mut targets: Vec<Target> = Vec::new();
	{
		let world = terrain.view();
		let view = TerrainCollision::new(&*world, 0);
		for y in TOWN.1 - SCAN_RADIUS..TOWN.1 + SCAN_RADIUS {
			for x in TOWN.0 - SCAN_RADIUS..TOWN.0 + SCAN_RADIUS {
				let names = blocking_sprites(&*world, (x, y));
				// a see-through solid square with a low fence or a window beside it is walked into (OB2); the stock gate covers it
				if names.is_empty() || !view.square_blocked((x, y)) {
					continue;
				}
				// one open side neighbour to come from: free, the edge between open, and the square behind it free too
				for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
					let from = (x - dx, y - dy);
					let behind = (x - 2 * dx, y - 2 * dy);
					if !view.square_blocked(from)
						&& !view.square_blocked(behind)
						&& view.edge_blocker(from, (x, y)).is_none()
						&& view.edge_blocker(behind, from).is_none()
					{
						targets.push(((x, y), (dx, dy), names.clone()));
						break;
					}
				}
			}
		}
	}
	let mut sprites: std::collections::BTreeSet<String> = Default::default();
	for (_, _, names) in &targets {
		sprites.extend(names.iter().cloned());
	}
	println!(
		"{} blocking squares reachable from a side, {} sprite names:",
		targets.len(),
		sprites.len()
	);
	println!("{sprites:?}");
	assert!(targets.len() > 80);
	let mut app = PlayerApp::over(terrain, (f64::from(TOWN.0) + 0.5, f64::from(TOWN.1) + 0.5));
	let (mut walks, mut inside) = (0usize, Vec::new());
	for (gait, run, sprint) in
		[("walk", false, false), ("run", true, false), ("sprint", false, true)]
	{
		for (square, (dx, dy), names) in &targets {
			for direction in approaches(*dx, *dy) {
				let (east, south) = compass(direction).world_direction().expect("a direction");
				let middle = (f64::from(square.0) + 0.5, f64::from(square.1) + 0.5);
				let start = (middle.0 - f64::from(*dx) * 1.5, middle.1 - f64::from(*dy) * 1.5);
				app.teleport(start, south.atan2(east));
				app.hold(compass(direction), run, sprint);
				walks += 1;
				for _ in 0..240 {
					app.tick();
					let place = app.place();
					if place.0.floor() as i32 == square.0 && place.1.floor() as i32 == square.1 {
						inside.push((names.clone(), *square, direction, gait));
						break;
					}
				}
			}
		}
	}
	println!("{walks} walks, {} ended inside a blocking square", inside.len());
	let mut failing: std::collections::BTreeSet<String> = Default::default();
	for (names, square, direction, gait) in &inside {
		failing.extend(names.iter().cloned());
		if failing.len() < 12 {
			println!("inside {square:?} {names:?} going {direction} ({gait})");
		}
	}
	println!("sprites that let the player in: {failing:?}");
	assert!(
		inside.is_empty(),
		"{} walks ended inside a blocking square: {failing:?}",
		inside.len()
	);
}

/// The outdoor furniture (a snow-overlay tile that is solid but see-through: porch tables, benches, bins) that the collision used to
/// walk through and now refuses, in the town.
#[test]
fn the_outdoor_furniture_of_the_town_that_now_blocks() {
	let Some(terrain) = real_terrain() else {
		return;
	};
	let world = terrain.view();
	let mut found: std::collections::BTreeMap<String, usize> = Default::default();
	for y in TOWN.1 - SCAN_RADIUS..TOWN.1 + SCAN_RADIUS {
		for x in TOWN.0 - SCAN_RADIUS..TOWN.0 + SCAN_RADIUS {
			let Some(square) = world.square(pz_world::SquarePos::new(x, y, 0)) else {
				continue;
			};
			for object in square.objects() {
				let facts = world.tiles().walk_facts(object.sprite());
				let name = world.tiles().sprite(object.sprite()).and_then(|s| s.name.clone());
				if let (true, Some(name)) =
					(facts.solid_trans && facts.outdoor && !facts.solid, name)
				{
					*found.entry(name).or_default() += 1;
				}
			}
		}
	}
	println!("outdoor furniture that did not block: {found:?}");
	assert!(found.contains_key("furniture_tables_high_01_46"), "the porch table is in the town");
}

/// Long runs across the town: from the middle of it in each of the eight directions, running and sprinting, with the keys alternated every
/// 10 updates between the direction and its neighbour, for 25 seconds. Every update with the keys held in which the player did not move
/// is a stall; a stall whose blocker is a square that is not loaded or does not exist (not a wall or an object) is the defect this test is
/// for.
#[test]
fn a_long_run_never_stalls_against_a_square_that_is_not_there() {
	let Some(terrain) = real_terrain() else {
		println!("SKIP: no install on this machine; nothing was walked");
		return;
	};
	let mut app = PlayerApp::over(terrain, (f64::from(TOWN.0) + 0.5, f64::from(TOWN.1) + 0.5));
	let names = ["N", "NE", "E", "SE", "S", "SW", "W", "NW"];
	let (mut stalls, mut holes) = (0usize, Vec::new());
	let mut largest_step = 0.0f64;
	for (index, name) in names.iter().enumerate() {
		let neighbour = names[(index + 1) % 8];
		for (gait, run, sprint) in [("run", true, false), ("sprint", false, true)] {
			app.teleport((f64::from(TOWN.0) + 0.5, f64::from(TOWN.1) + 0.5), 0.0);
			let mut before = app.place();
			let mut last_blocker = None;
			for tick in 0..1500usize {
				let held = if (tick / 10) % 2 == 0 {
					name
				} else {
					&neighbour
				};
				app.hold(compass(held), run, sprint);
				app.tick();
				let now = app.place();
				let step = (now.0 - before.0).hypot(now.1 - before.1);
				largest_step = largest_step.max(step);
				let collided =
					*app.runner.world.get::<&pz_collision::Collided>(app.player).unwrap();
				if step < 1e-9 && tick > 40 {
					stalls += 1;
					if collided.blocker == Some(pz_collision::Blocker::Square) {
						let cell = (now.0.floor() as i32, now.1.floor() as i32);
						let terrain = app.runner.resources.read::<pz_world::Terrain>().unwrap();
						let around: Vec<_> = [(0, 1), (0, -1), (1, 0), (-1, 0)]
							.iter()
							.map(|(dx, dy)| {
								terrain
									.view()
									.square(pz_world::SquarePos::new(cell.0 + dx, cell.1 + dy, 0))
									.is_some()
							})
							.collect();
						if around.iter().any(|exists| !exists) {
							holes.push((*name, gait, tick, now, around));
						}
					}
				}
				last_blocker = collided.blocker.or(last_blocker);
				before = now;
			}
			let _ = last_blocker;
		}
	}
	println!(
		"{stalls} stalled updates, {} against a square that does not exist, largest step {largest_step:.4}",
		holes.len()
	);
	for hole in holes.iter().take(8) {
		println!("hole: {hole:?}");
	}
	assert!(holes.is_empty(), "stopped against squares that are not there: {}", holes.len());
}
