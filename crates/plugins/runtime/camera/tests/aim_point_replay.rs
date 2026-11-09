//! The point the mouse points at, against the stock client's aim direction (golden run `explore-ex3`, tags `aim_right_*`, not committed):
//! the player aimed at the window point (900, 360) of a 1280 by 720 window at zoom 1 from many places, walking and standing, and the
//! trace holds its position and the direction it was given every update. The direction at an update comes from the place and the camera
//! offsets of the update before. Skipped with a message when the golden run is not on this machine. This replay does not write to the
//! camera harness's report: it is a check of the aim point, not of the camera's frame.

use pz_camera::logic::aim_point::{AIM_ORIGIN_HEIGHT, MouseView, mouse_world_point};
use pz_camera::logic::pointer::game_pointer;
use pz_camera::logic::view_geometry::Viewport;
use pz_render_shared::projection::{Camera, FollowedPosition};
use serde_json::Value;

const GOLDEN: &str = ".local/motion/explore-ex3/mod_output.jsonl";
/// The window point the stock client was told to aim at; the game reads it as the pair of camera P10.
const SCRIPT_POINTER: (f32, f32) = (900.0, 360.0);
const WINDOW: (u32, u32) = (1280, 720);
/// The direction the stock gave, to this many degrees (root mean square). This run alone fits 0.048 at the height 0.4952, the aiming grid
/// of player-aiming AIM-F4 fits 0.4927 (0.052); at that height this run reads 0.200 root mean square and 0.598 worst: the two data sets
/// differ by half a pixel of the aim origin's row.
const RMS_WITHIN_DEGREES: f64 = 0.25;
const WORST_WITHIN_DEGREES: f64 = 0.7;

struct Step {
	update: u64,
	at: (f64, f64),
	direction_degrees: f64,
}

fn steps() -> Option<Vec<Step>> {
	let path = pz_core::local_config::repo_root().join(GOLDEN);
	let Ok(text) = std::fs::read_to_string(path) else {
		println!("SKIP: {GOLDEN} is missing on this machine; nothing was compared");
		return None;
	};
	let mut steps = Vec::new();
	for line in text.lines() {
		let Ok(row) = serde_json::from_str::<Value>(line) else {
			continue;
		};
		let (Some(p), Some("row")) = (row.get("p"), row["kind"].as_str()) else {
			continue;
		};
		let aiming = p["flags"]["isAiming"].as_bool().unwrap_or(false);
		let tagged = row["tag"].as_str().is_some_and(|tag| tag.starts_with("aim_right"));
		let (Some(x), Some(y), Some(direction), Some(update)) =
			(p["x"].as_f64(), p["y"].as_f64(), p["ang"].as_f64(), row["n"].as_u64())
		else {
			continue;
		};
		if aiming && tagged {
			steps.push(Step {
				update,
				at: (x, y),
				direction_degrees: direction,
			});
		}
	}
	Some(steps)
}

fn view_of(at: (f64, f64)) -> MouseView {
	let camera = Camera::following(
		FollowedPosition {
			x: at.0,
			y: at.1,
			level: 0.0,
		},
		1.0,
		WINDOW.0,
		WINDOW.1,
	);
	MouseView {
		offsets: (camera.offset_x as i32, camera.offset_y as i32),
		zoom: 1.0,
		viewport: Viewport {
			left: 0,
			top: 0,
			width: WINDOW.0 as i32,
			height: WINDOW.1 as i32,
		},
		level: 0.0,
	}
}

#[test]
fn the_aim_point_gives_the_direction_the_stock_turned_to() {
	let Some(steps) = steps() else {
		return;
	};
	let pointer = game_pointer(SCRIPT_POINTER, WINDOW, false);
	let (mut squares, mut worst, mut count) = (0.0_f64, 0.0_f64, 0_u32);
	for pair in steps.windows(2) {
		if pair[1].update != pair[0].update + 1 {
			continue;
		}
		let from = pair[0].at;
		let point = mouse_world_point(&view_of(from), pointer, AIM_ORIGIN_HEIGHT);
		let ours = (point.1 - from.1).atan2(point.0 - from.0).to_degrees();
		let miss = ours - pair[1].direction_degrees;
		squares += miss * miss;
		worst = worst.max(miss.abs());
		count += 1;
	}
	assert!(count > 1000, "{count} updates");
	let rms = (squares / f64::from(count)).sqrt();
	println!("aim point: {count} updates, root mean square {rms:.3} degrees, worst {worst:.3}");
	assert!(rms < RMS_WITHIN_DEGREES && worst < WORST_WITHIN_DEGREES, "{rms} {worst}");
}
