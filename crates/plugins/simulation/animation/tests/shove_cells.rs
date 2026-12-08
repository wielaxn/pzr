//! The shove key's reach and cone against the stock's cells (task WPN-10b; spec sim/player-combat.md PA12, PA13; sim/weapon-melee.md "Measured on the stock: the
//! shove, the stomp, the knife close kill and the shove cells"): the real shove key at one zombie that looks at the player, 674 swings of golden
//! `wpn4_geom-20261122T100923Z-3347a4` (`.local/golden/wpn_probes4/`): the 9 distances times 9 angles of the old script-made grid (162 swings), the cone's edges
//! at 0.6 to 1.3 tiles (320) and the reach at 0 and 30 degrees (192), with the hands empty and with the bat in them. Each swing is judged at the places the players
//! and the zombie had at the collision moment, which the golden records.
//!
//! The reach and the body points of the cone were fitted to the 512 edge and reach cells; the 162 grid cells were held out.

use pz_actors::combat::hit_list::{Candidate, Swinger, TargetPosture};
use pz_actors::combat::shove::{shove_shape, shoved_targets};
use pz_core::local_config::{oracle_install, repo_root};
use pz_items::environment::ItemEnvironment;

const GOLDEN: &str = ".local/golden/wpn_probes4/wpn4_geom-20261122T100923Z-3347a4/mod_output.jsonl";

/// One swing of the golden: the player's place and aim, the zombie's place at the collision moment and whether the shove hit it.
struct Cell {
	tag: String,
	player: (f64, f64),
	aim: (f64, f64),
	zombie: (f64, f64),
	hit: bool,
}

fn golden_cells() -> Option<Vec<Cell>> {
	let text = std::fs::read_to_string(repo_root().join(GOLDEN)).ok()?;
	let cells = text
		.lines()
		.filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
		.filter(|row| row["ev"] == "s4_shot")
		.filter_map(|row| {
			let tag = row["tag"].as_str().filter(|tag| tag.starts_with("geom."))?.to_owned();
			let numbers: Vec<f64> = row["geom"]
				.as_str()?
				.split(',')
				.take(6)
				.filter_map(|number| number.parse().ok())
				.collect();
			let [px, py, ax, ay, zx, zy] = numbers[..] else {
				return None;
			};
			Some(Cell {
				tag,
				player: (px, py),
				aim: (ax, ay),
				zombie: (zx, zy),
				hit: row["nhit"].as_i64()? > 0,
			})
		})
		.collect();
	Some(cells)
}

/// Whether the shove of ours reaches the zombie of the cell, which looks at the player.
fn ours_hits(cell: &Cell, shape: &pz_actors::combat::hit_list::SwingShape) -> bool {
	let length = cell.aim.0.hypot(cell.aim.1);
	let swinger = Swinger {
		x: cell.player.0,
		y: cell.player.1,
		level: 0,
		forward: (cell.aim.0 / length, cell.aim.1 / length),
	};
	let toward_player = (cell.player.1 - cell.zombie.1).atan2(cell.player.0 - cell.zombie.0);
	let zombie = Candidate {
		x: cell.zombie.0,
		y: cell.zombie.1,
		level: 0,
		posture: TargetPosture::Standing,
		facing: toward_player,
	};
	!shoved_targets(&swinger, shape, &[zombie]).is_empty()
}

// ledger: sim.player.combat.cone.001, sim.player.combat.range.001
#[test]
fn the_shove_key_hits_the_cells_the_stock_hit_with_the_cone_beyond_60_degrees_on_one_side_only() {
	let (Some(cells), Ok(install)) = (golden_cells(), oracle_install()) else {
		eprintln!("skipped: no golden or no install");
		return;
	};
	let scripts = ItemEnvironment::load_install(&install).expect("the item scripts");
	let bare_hands = scripts.weapon_script("Base.BareHands").expect("the bare-hands script");
	assert_eq!(
		(bare_hands.max_range, bare_hands.min_angle, bare_hands.max_hit_count),
		(1.1, 0.5, 3),
		"the numbers of the install's script"
	);
	let shape = shove_shape(&bare_hands, false, false);
	assert_eq!(cells.len(), 674, "the geom swings of the run");
	let differing = |part: fn(&str) -> bool| {
		cells
			.iter()
			.filter(|cell| part(&cell.tag) && ours_hits(cell, &shape) != cell.hit)
			.count()
	};
	let fitted = differing(|tag| tag != "geom.grid");
	let held_out = differing(|tag| tag == "geom.grid");
	eprintln!("shove cells: {fitted} of 512 edge and reach swings differ (fitted), {held_out} of 162 grid swings (held out)");
	assert!(fitted <= 6, "{fitted} of the 512 fitted swings differ");
	assert_eq!(held_out, 0, "the 162 held-out grid swings");
}
