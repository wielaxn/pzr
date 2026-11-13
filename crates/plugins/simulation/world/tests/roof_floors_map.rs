//! The roof floors (spec `spec/render/cutaway.md` C31) on the stock map, against the listings the stock game wrote when a player stood over a
//! room: the squares that gained a floor and the floor's sprite (stock runs `roof*` of `.local/motion`, solo probes `roof_floors.lua`,
//! `roof_floors2.lua`). Skipped, with a message, when the install or a run is not on this machine.

use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};

use pz_core::WorldSeed;
use pz_probe_kit::config::{oracle_install, repo_root};
use pz_world::edit::{WorldCommands, WorldEdit};
use pz_world::roof_floors::{floor_sprite_name, plan_roof_floors};
use pz_world::{
	BasementSource, ErosionSetup, RoomId, SquareArea, SquarePos, WorldBuilder, WorldLoad, WorldMap,
	WorldRecipe, WorldView,
};

/// The sprites the rule can add (spec C31 c), to tell a floor of the rule from any other object that appeared.
const RULE_FLOORS: [&str; 11] = [
	"carpentry_02_57",
	"roofs_01_22",
	"roofs_01_54",
	"roofs_02_22",
	"invisible_01_0",
	"roofs_03_22",
	"roofs_03_54",
	"roofs_04_22",
	"roofs_04_54",
	"roofs_05_22",
	"roofs_05_54",
];
/// How far round the player's square the world is made before the rule runs.
const LOAD_MARGIN: i32 = 24;

type Place = (i32, i32, i32);
type Listing = HashMap<Place, Vec<String>>;

/// A visit the stock probes made: the run, the place's tag in the run's listing, and the square the player stood on.
struct Visit {
	run: &'static str,
	tag: &'static str,
	player: Place,
}

fn install() -> Option<PathBuf> {
	match oracle_install() {
		Ok(install) => Some(install),
		Err(reason) => {
			eprintln!("skipped: the install is not available ({reason})");
			None
		}
	}
}

fn world() -> Option<WorldMap> {
	let mut erosion = ErosionSetup::default_in(&repo_root());
	erosion.draw_table = PathBuf::from("/nonexistent/draw-table.bin");
	let mut recipe = WorldRecipe::new(install()?, erosion);
	recipe.seed = WorldSeed::new("pzr");
	recipe.basements = BasementSource::Off;
	Some(WorldBuilder::build(recipe).expect("the world builds"))
}

fn run_folder(prefix: &str) -> Option<PathBuf> {
	let motion = repo_root().join(".local/motion");
	let found =
		std::fs::read_dir(motion).ok()?.filter_map(Result::ok).map(|entry| entry.path()).find(
			|path| path.file_name().is_some_and(|name| name.to_string_lossy().starts_with(prefix)),
		)?;
	found.join("mod_output.jsonl").is_file().then_some(found)
}

/// The listings of a run by tag; the first listing of a tag stands (a later visit to the same place lists it again).
fn listings(folder: &Path) -> HashMap<String, Listing> {
	let text = std::fs::read_to_string(folder.join("mod_output.jsonl")).expect("the run's log");
	let mut by_tag: HashMap<String, Listing> = HashMap::new();
	for line in text.lines() {
		let Ok(value) = serde_json::from_str::<serde_json::Value>(line) else {
			continue;
		};
		if value["ev"] != "sq" {
			continue;
		}
		let tag = value["tag"].as_str().expect("a tag").to_owned();
		let at = (
			value["x"].as_i64().expect("x") as i32,
			value["y"].as_i64().expect("y") as i32,
			value["z"].as_i64().expect("z") as i32,
		);
		let objects = value["objs"]
			.as_array()
			.expect("objects")
			.iter()
			.map(|name| name.as_str().expect("a name").to_owned())
			.collect();
		by_tag.entry(tag).or_default().entry(at).or_insert(objects);
	}
	by_tag
}

/// The squares of the listing that gained a floor of the rule between two listings, with the floor.
fn stock_floors(
	before: &Listing,
	after: &Listing,
) -> BTreeMap<Place, String> {
	let mut floors = BTreeMap::new();
	for (at, objects) in after {
		let had = before.get(at).cloned().unwrap_or_default();
		for floor in RULE_FLOORS {
			let count = |list: &[String]| list.iter().filter(|name| *name == floor).count();
			if count(objects) > count(&had) {
				floors.insert(*at, floor.to_owned());
			}
		}
	}
	floors
}

fn names_at(
	world: &WorldMap,
	at: Place,
) -> Vec<String> {
	world
		.square(SquarePos::new(at.0, at.1, at.2))
		.map(|square| {
			square.objects().map(|object| world.tiles().name(object.sprite()).to_owned()).collect()
		})
		.unwrap_or_default()
}

/// The squares of `squares` that gained a floor of the rule in our world while `visit` ran.
fn our_floors(
	world: &mut WorldMap,
	player: Place,
	squares: &[Place],
) -> (BTreeMap<Place, String>, Option<usize>) {
	world.ensure_area(SquareArea::around(player.0, player.1, LOAD_MARGIN));
	let before: Listing = squares.iter().map(|&at| (at, names_at(world, at))).collect();
	let Some(plan) = plan_roof_floors(world, SquarePos::new(player.0, player.1, player.2)) else {
		return (BTreeMap::new(), None);
	};
	let mut commands = WorldCommands::new();
	plan.edits.iter().for_each(|edit| commands.record(edit.clone()));
	let mut entities = pz_world::types::Entities::new();
	let applied = world.editor(&mut entities).apply_all(&mut commands);
	assert!(applied.refused.is_empty(), "refused edits: {:?}", applied.refused);
	assert!(world.is_roof_fixed(plan.room));
	let after: Listing = squares.iter().map(|&at| (at, names_at(world, at))).collect();
	(stock_floors(&before, &after), Some(plan.floors))
}

/// Our floors against the stock's for every visit; returns the differences as text.
fn differences(visits: &[Visit]) -> Option<Vec<String>> {
	let mut world = world()?;
	let mut out = Vec::new();
	for visit in visits {
		let Some(folder) = run_folder(visit.run) else {
			eprintln!("skipped: the stock run {} is not on this machine", visit.run);
			return None;
		};
		let by_tag = listings(&folder);
		let (before, after) = both_listings(&by_tag, visit.tag);
		let stock = stock_floors(before, after);
		let squares: Vec<Place> = after.keys().copied().collect();
		let (ours, _) = our_floors(&mut world, visit.player, &squares);
		for (at, floor) in &stock {
			if ours.get(at) != Some(floor) {
				out.push(format!(
					"{}: stock {floor} at {at:?}, ours {:?}",
					visit.tag,
					ours.get(at)
				));
			}
		}
		for (at, floor) in &ours {
			if !stock.contains_key(at) {
				out.push(format!("{}: ours {floor} at {at:?}, the stock has none", visit.tag));
			}
		}
		eprintln!("{}: stock {} floors, ours {}", visit.tag, stock.len(), ours.len());
	}
	Some(out)
}

fn both_listings<'a>(
	by_tag: &'a HashMap<String, Listing>,
	tag: &str,
) -> (&'a Listing, &'a Listing) {
	let find = |names: [String; 2]| names.iter().find_map(|name| by_tag.get(name));
	let before = find([format!("{tag}_before"), format!("{tag}_before_roof")]);
	let after = find([format!("{tag}_after"), format!("{tag}_after_roof")]);
	(before.expect("a before listing"), after.expect("an after listing"))
}

#[test]
fn the_stock_rooms_of_the_first_probe_get_the_stock_floors() {
	let visits = [
		Visit {
			run: "roof-2026",
			tag: "warehouse",
			player: (10614, 9307, 3),
		},
		Visit {
			run: "roof-2026",
			tag: "shed_b",
			player: (10706, 9409, 1),
		},
		Visit {
			run: "roof-2026",
			tag: "shed_a",
			player: (10703, 9409, 1),
		},
		Visit {
			run: "roof-2026",
			tag: "tilted",
			player: (10650, 9391, 2),
		},
	];
	if let Some(differences) = differences(&visits) {
		assert!(differences.is_empty(), "{differences:#?}");
	}
}

#[test]
fn the_rooms_of_the_second_probe_get_the_stock_floors() {
	let visits = [
		Visit {
			run: "roof6-",
			tag: "medical",
			player: (10862, 10040, 1),
		},
		Visit {
			run: "roof6-",
			tag: "empty",
			player: (10772, 9806, 1),
		},
		Visit {
			run: "roof6-",
			tag: "storageunit",
			player: (10697, 10132, 1),
		},
		Visit {
			run: "roof6-",
			tag: "livingroom",
			player: (10676, 9876, 1),
		},
		Visit {
			run: "roof6-",
			tag: "motelroom",
			player: (10752, 10572, 2),
		},
		Visit {
			run: "roof6-",
			tag: "garage",
			player: (10752, 10588, 2),
		},
	];
	if let Some(differences) = differences(&visits) {
		assert!(differences.is_empty(), "{differences:#?}");
	}
}

#[test]
fn the_church_office_and_the_open_restaurant() {
	let visits = [
		Visit {
			run: "roof_officechurch",
			tag: "officechurch",
			player: (10769, 10168, 2),
		},
		Visit {
			run: "roof_restaurantdining",
			tag: "restaurantdining",
			player: (10619, 10036, 1),
		},
	];
	if let Some(differences) = differences(&visits) {
		let church_extra = ["(10769, 10164, 5)", "(10769, 10165, 5)"];
		let unexpected: Vec<&String> = differences
			.iter()
			.filter(|line| {
				!(line.contains("the stock has none")
					&& church_extra.iter().any(|at| line.contains(at)))
			})
			.collect();
		assert!(unexpected.is_empty(), "{unexpected:#?}");
		assert_eq!(
			differences.len(),
			2,
			"the two level-5 squares the model floors and the stock does not"
		);
	}
}

#[test]
fn a_room_is_fixed_once() {
	let Some(mut world) = world() else {
		return;
	};
	let player = SquarePos::new(10862, 10040, 1);
	world.ensure_area(SquareArea::around(player.x, player.y, LOAD_MARGIN));
	let plan = plan_roof_floors(&world, player).expect("the medical room's roof");
	assert_eq!(plan.floors, 6);
	let mut commands = WorldCommands::new();
	plan.edits.iter().for_each(|edit| commands.record(edit.clone()));
	let mut entities = pz_world::types::Entities::new();
	world.editor(&mut entities).apply_all(&mut commands);
	assert!(world.is_roof_fixed(plan.room));
	assert!(plan_roof_floors(&world, player).is_none(), "a fixed room does nothing");
	let _ = RoomId(0);
}

/// C31 c: the floor of each roof group. The install's tile data gives the flat tile of every group but 4 (which names the invisible floor)
/// and 0 (carpentry); the table of the spec is the test.
#[test]
fn the_tile_data_gives_the_floor_of_each_roof_group_of_the_spec() {
	let Some(world) = world() else {
		return;
	};
	let table = [
		(0, "carpentry_02_57"),
		(1, "roofs_01_22"),
		(2, "roofs_01_54"),
		(3, "roofs_02_22"),
		(4, "invisible_01_0"),
		(5, "roofs_03_22"),
		(6, "roofs_03_54"),
		(7, "roofs_04_22"),
		(8, "roofs_04_54"),
		(9, "roofs_05_22"),
		(10, "roofs_05_54"),
	];
	for (group, name) in table {
		assert_eq!(floor_sprite_name(&world, group).as_deref(), Some(name), "group {group}");
	}
}

/// The area of the map round the spawn (streets, power lines, street lamps, shops, houses) that the "nothing else changes" test visits.
const SPAWN_AREA: (i32, i32, i32, i32) = (10560, 9280, 10900, 10700);
/// The tile sets of lamps, power lines and wires: a roof floor never goes on a square that holds one.
const LAMP_AND_LINE_TILESETS: [&str; 2] = ["lighting_outdoor", "street_decoration"];
/// The highest level a floor can land on (C31 b).
const HIGHEST_LEVEL: i32 = 7;

type Snapshot = BTreeMap<Place, Vec<String>>;

fn snapshot(
	world: &WorldMap,
	(x0, y0, x1, y1): (i32, i32, i32, i32),
) -> Snapshot {
	let mut squares = Snapshot::new();
	for y in y0..y1 {
		for x in x0..x1 {
			for z in 0..=HIGHEST_LEVEL {
				if world.square(SquarePos::new(x, y, z)).is_some() {
					squares.insert((x, y, z), names_at(world, (x, y, z)));
				}
			}
		}
	}
	squares
}

fn floor_squares_of(plan: &pz_world::roof_floors::RoofFloorPlan) -> Vec<Place> {
	plan.edits
		.iter()
		.filter_map(|edit| match edit {
			WorldEdit::PlaceObject {
				pos,
				..
			} => Some((pos.x, pos.y, pos.z)),
			_ => None,
		})
		.collect()
}

/// Every room of every building of the area, once: a player over each of its squares on each level above it, the first that triggers.
fn fix_every_room_of(
	world: &mut WorldMap,
	area: (i32, i32, i32, i32),
) -> Vec<Place> {
	let mut floors = Vec::new();
	let buildings: Vec<_> = world.listed_buildings().collect();
	for building in buildings {
		let rooms: Vec<_> = world.rooms_of_building(building).cloned().collect();
		for room in rooms.iter().filter(|room| room.level >= 0) {
			let inside = room.bounds.x >= area.0
				&& room.bounds.x2 <= area.2
				&& room.bounds.y >= area.1
				&& room.bounds.y2 <= area.3;
			if !inside {
				continue;
			}
			let plan = room
				.rects
				.iter()
				.flat_map(|rect| {
					(rect.y..rect.y + rect.height)
						.flat_map(move |y| (rect.x..rect.x + rect.width).map(move |x| (x, y)))
				})
				.flat_map(|(x, y)| (room.level + 1..=HIGHEST_LEVEL).map(move |z| (x, y, z)))
				.find_map(|(x, y, z)| plan_roof_floors(world, SquarePos::new(x, y, z)));
			let Some(plan) = plan else {
				continue;
			};
			floors.extend(floor_squares_of(&plan));
			let mut commands = WorldCommands::new();
			plan.edits.iter().for_each(|edit| commands.record(edit.clone()));
			let applied =
				world.editor(&mut pz_world::types::Entities::new()).apply_all(&mut commands);
			assert!(applied.refused.is_empty(), "refused edits: {:?}", applied.refused);
		}
	}
	floors
}

/// The owner's report (2026-11-11): the roof floors break things in normal view, lamps and power lines among them. On the map round the spawn
/// (2000 rooms, about 1000 floors): no floor lands on a lamp or a line, no object is taken away that is not a floor, a plant or a grass sheet,
/// and every square that changes gains exactly one object at the end of its list, whatever else it holds, in the order it had.
#[test]
fn the_floors_leave_every_other_object_of_the_spawn_area_alone() {
	let Some(mut world) = world() else {
		return;
	};
	let (x0, y0, x1, y1) = SPAWN_AREA;
	world.ensure_area(SquareArea::around((x0 + x1) / 2, (y0 + y1) / 2, (x1 - x0).max(y1 - y0) / 2));
	let before = snapshot(&world, SPAWN_AREA);
	let floors = fix_every_room_of(&mut world, SPAWN_AREA);
	let after = snapshot(&world, SPAWN_AREA);
	assert!(floors.len() > 500, "the area holds many roofs: {}", floors.len());
	for (at, now) in &after {
		let Some(was) = before.get(at) else {
			assert_eq!(now.len(), 1, "a square the floor made holds the floor alone: {at:?}");
			continue;
		};
		if now == was {
			continue;
		}
		assert!(floors.contains(at), "{at:?} changed and is no floor square: {was:?} to {now:?}");
		assert_eq!(
			&now[..was.len()],
			&was[..],
			"{at:?} lost or moved an object: {was:?} to {now:?}"
		);
		assert_eq!(now.len(), was.len() + 1, "{at:?} gains one object: {was:?} to {now:?}");
	}
	for at in &floors {
		let held = before.get(at).cloned().unwrap_or_default();
		let on_a_lamp_or_line =
			held.iter().any(|name| LAMP_AND_LINE_TILESETS.iter().any(|set| name.starts_with(set)));
		assert!(!on_a_lamp_or_line, "a floor went on a lamp or a line at {at:?}: {held:?}");
	}
}
