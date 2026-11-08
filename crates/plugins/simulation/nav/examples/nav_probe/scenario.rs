//! A navigation case line (`pzr-sim-scenario/1`, spec `navigation.md` "Harness") turned into squares for the path finder.
//!
//! The arena fields (`walls`, `blocks`, `doors`, `windows`, `things`) place pieces in a small [`Arena`]; the kinds of `things`
//! are those of the oracle's builder. A map case (`setup.map`) needs the real map: open ground stands in for the distance cases
//! and one lone opening for the map-opening cases; the stairs cases are not built (they need the real building).

use pz_nav::arena::{Arena, OpenGround, Side};
use pz_nav::{EdgePiece, NavView, Obstacle, VehicleHull};
use std::collections::HashMap;

use serde_json::Value;

/// The squares of one case and the shift between the case's coordinates and the arena's.
pub struct CaseSquares {
	pub view: Box<dyn NavView>,
	/// Subtracted from a case coordinate to give the arena coordinate.
	pub origin: (i32, i32),
}

/// What a case line cannot be built into.
pub enum Unbuildable {
	/// The case needs the real map (stairs of a building).
	NeedsRealMap,
	/// The line is malformed or names an unknown kind.
	Malformed(String),
}

/// The poses the oracle's debug spawn gave the vehicles of the hull cases, by case id (the oracle's `vehicle` lines).
pub type Poses = HashMap<String, Value>;

pub fn build(
	case: &Value,
	poses: &Poses,
) -> Result<CaseSquares, Unbuildable> {
	let setup = &case["setup"];
	if let Some(arena) = setup.get("arena") {
		return build_arena(arena, pose_of(case, poses)).map(|arena| CaseSquares {
			view: Box::new(arena),
			origin: (0, 0),
		});
	}
	let id = case["id"].as_str().unwrap_or_default();
	if id.starts_with("nav.map.distance") {
		return Ok(CaseSquares {
			view: Box::new(OpenGround),
			origin: (0, 0),
		});
	}
	if id.starts_with("nav.map.Iso") {
		return build_lone_opening(case);
	}
	Err(Unbuildable::NeedsRealMap)
}

fn number(value: &Value) -> Result<i32, Unbuildable> {
	value
		.as_i64()
		.map(|n| n as i32)
		.ok_or_else(|| Unbuildable::Malformed(format!("not a number: {value}")))
}

fn side_of(value: &Value) -> Result<Side, Unbuildable> {
	match value.as_str() {
		Some("N") => Ok(Side::North),
		Some("W") => Ok(Side::West),
		_ => Err(Unbuildable::Malformed(format!("not a side: {value}"))),
	}
}

fn build_arena(
	arena: &Value,
	pose: Option<&Value>,
) -> Result<Arena, Unbuildable> {
	let width = number(&arena["size"])?;
	let height = arena.get("height").map_or(Ok(width), number)?;
	let mut squares = Arena::new(width, height);
	for wall in list(arena, "walls") {
		put_edge(&mut squares, wall, EdgePiece::ThumpWall)?;
	}
	for block in list(arena, "blocks") {
		squares.set_obstacle(number(&block[0])?, number(&block[1])?, Obstacle::ThumpBlock);
	}
	for door in list(arena, "doors") {
		put_edge(&mut squares, door, EdgePiece::Door)?;
	}
	for window in list(arena, "windows") {
		put_edge(&mut squares, window, EdgePiece::BareSash)?;
	}
	for thing in list(arena, "things") {
		place_thing(&mut squares, thing, pose)?;
	}
	Ok(squares)
}

fn list<'a>(
	arena: &'a Value,
	key: &str,
) -> &'a [Value] {
	arena.get(key).and_then(Value::as_array).map_or(&[], Vec::as_slice)
}

fn put_edge(
	squares: &mut Arena,
	entry: &Value,
	piece: EdgePiece,
) -> Result<(), Unbuildable> {
	squares.set_edge(number(&entry[0])?, number(&entry[1])?, side_of(&entry[2])?, piece);
	Ok(())
}

fn place_thing(
	squares: &mut Arena,
	thing: &Value,
	pose: Option<&Value>,
) -> Result<(), Unbuildable> {
	let kind = thing["kind"].as_str().unwrap_or_default();
	let (x, y) = (number(&thing["x"])?, number(&thing["y"])?);
	if kind == "vehicle" {
		squares.add_hull(vehicle_hull(thing, x, y, pose));
		return Ok(());
	}
	if let Some(obstacle) = square_obstacle(kind, thing) {
		squares.set_obstacle(x, y, obstacle);
		return Ok(());
	}
	if let Some(piece) = edge_piece(kind, thing) {
		squares.set_edge(x, y, side_of(&thing["dir"])?, piece);
		return Ok(());
	}
	if FREE_KINDS.contains(&kind) {
		return Ok(());
	}
	Err(Unbuildable::Malformed(format!("unknown kind {kind}")))
}

/// Things a route does not notice (spec N12, N14).
///
/// A low office partition is among them: the oracle's routes cross it as if it were not there (no flagged corner point, a straight run
/// across it, spec N12 table).
const FREE_KINDS: [&str; 7] =
	["water", "fire", "fire2", "campfire", "zombie_at", "player_at", "cubicle"];

fn square_obstacle(
	kind: &str,
	thing: &Value,
) -> Option<Obstacle> {
	match kind {
		"solid" | "wardrobe" | "bed" | "lowtable" | "bigtree" => Some(Obstacle::Solid),
		"block" => Some(Obstacle::ThumpBlock),
		"campfire_lit" => Some(Obstacle::LitFire),
		"bush" => Some(Obstacle::Vegetation),
		"plant" => Some(Obstacle::Plant),
		"tree" if thing.get("sprite").is_some() => Some(Obstacle::Vegetation),
		"tree" => Some(Obstacle::Solid),
		_ => None,
	}
}

fn edge_piece(
	kind: &str,
	thing: &Value,
) -> Option<EdgePiece> {
	match kind {
		"wall" => Some(EdgePiece::ThumpWall),
		"mapwall" => Some(EdgePiece::Wall),
		"door" | "doorfull" | "mapdoorframe" => Some(EdgePiece::Door),
		"window" => Some(EdgePiece::BareSash),
		"windowfull" => Some(EdgePiece::Window {
			open: thing["state"].as_str() == Some("open"),
		}),
		"mapwindow" => Some(EdgePiece::WindowHole),
		"lowfence" | "brokenfence" => Some(EdgePiece::LowFence),
		"tallfence" => Some(EdgePiece::TallFence),
		_ => None,
	}
}

/// A map-opening case: one door or window between the two squares of the first step, in open ground.
fn build_lone_opening(case: &Value) -> Result<CaseSquares, Unbuildable> {
	let id = case["id"].as_str().unwrap_or_default();
	let parts: Vec<&str> = id.split('.').collect();
	let [_, _, class, place, state] = parts.as_slice() else {
		return Err(Unbuildable::Malformed(format!("odd opening id {id}")));
	};
	let (position, side) = place.split_at(place.len() - 1);
	let (x, y) = position
		.split_once('_')
		.and_then(|(x, y)| Some((x.parse::<i32>().ok()?, y.parse::<i32>().ok()?)))
		.ok_or_else(|| Unbuildable::Malformed(format!("odd opening place {place}")))?;
	let origin = (x - 4, y - 4);
	let mut squares = Arena::new(8, 8);
	let piece = match *class {
		"IsoDoor" => EdgePiece::Door,
		_ => EdgePiece::Window {
			open: *state == "open",
		},
	};
	let side = if side == "N" {
		Side::North
	} else {
		Side::West
	};
	squares.set_edge(4, 4, side, piece);
	Ok(CaseSquares {
		view: Box::new(squares),
		origin,
	})
}

/// The oracle's pose for the vehicle of a case: the hull case of the same script and facing (`nav.hull.<Script>.<Facing>`).
fn pose_of<'a>(
	case: &Value,
	poses: &'a Poses,
) -> Option<&'a Value> {
	let id = case["id"].as_str()?;
	let parts: Vec<&str> = id.split('.').collect();
	let [_, kind, script, facing] = parts.as_slice() else {
		return None;
	};
	(*kind == "hull" || *kind == "vehicle")
		.then(|| poses.get(&format!("nav.hull.{script}.{facing}")))?
}

/// Half the width and half the length of the vehicles of the cases that have no recorded pose, in squares, taken from the corner points
/// of the oracle's routes round them (spec N12). The parked vehicle stands a few degrees off its axis in the oracle; that is not modelled
/// here.
const VEHICLE_HALF_EXTENTS: [(&str, (f64, f64)); 4] = [
	("Base.CarNormal", (0.996, 2.328)),
	("Base.SmallCar", (0.622, 1.566)),
	("Base.PickUpVan", (0.715, 1.911)),
	("Base.VanSpiffo", (0.856, 2.034)),
];

/// The hull of a vehicle: from the pose the oracle recorded (position, forward vector, script extents, centre of mass offset), else an
/// upright rectangle centred on the square's corner.
fn vehicle_hull(
	thing: &Value,
	x: i32,
	y: i32,
	pose: Option<&Value>,
) -> VehicleHull {
	match pose {
		Some(pose) => hull_from_pose(pose),
		None => upright_hull(thing, x, y),
	}
}

/// The hull of a recorded pose: centred on the position moved along the forward vector by the centre of mass offset, as wide as the
/// script's width and as long as its length.
fn hull_from_pose(pose: &Value) -> VehicleHull {
	let number = |value: &Value| value.as_f64().unwrap_or(0.0);
	let forward = (number(&pose["fx"]), number(&pose["fz"]));
	let norm = forward.0.hypot(forward.1);
	let along_centre = number(&pose["com"][2]);
	let centre = (
		number(&pose["x"]) + forward.0 / norm * along_centre,
		number(&pose["y"]) + forward.1 / norm * along_centre,
	);
	VehicleHull::rectangle(centre, forward, number(&pose["ext"][0]), number(&pose["ext"][2]), 0)
}

fn upright_hull(
	thing: &Value,
	x: i32,
	y: i32,
) -> VehicleHull {
	let script = thing["script"].as_str().unwrap_or("Base.CarNormal");
	let (across, along) = VEHICLE_HALF_EXTENTS
		.iter()
		.find(|(name, _)| *name == script)
		.map_or((0.996, 2.328), |(_, half)| *half);
	let facing_east_west = matches!(thing["facing"].as_str(), Some("E" | "W"));
	let (half_x, half_y) = if facing_east_west {
		(along, across)
	} else {
		(across, along)
	};
	let (centre_x, centre_y) = (f64::from(x), f64::from(y));
	VehicleHull {
		corners: [
			(centre_x - half_x, centre_y - half_y),
			(centre_x + half_x, centre_y - half_y),
			(centre_x + half_x, centre_y + half_y),
			(centre_x - half_x, centre_y + half_y),
		],
		level: 0,
	}
}
