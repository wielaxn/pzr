//! The stock camera against the oracle's trace of the same scripted runs (golden run `camsuite3`, 47,800 updates of the stock client;
//! checkers `tests/oracle/camera/`). Each test feeds the recorded inputs of a frame (the player's place, the mouse, the aim flag, the
//! wheel, the clock) to the camera plugin and compares the numbers it publishes with the numbers the stock client read in that frame.
//! Skipped with a message when the golden run is not on this machine. Results are also appended to the file `PZR_CAMERA_REPORT` names,
//! for the harness `tools/parity/camera`.

mod support;

use std::collections::BTreeMap;

use pz_camera::ecs::resources::options::CameraOptions;
use pz_camera::logic::rules::CameraRules;
use pz_camera::logic::view_geometry::{offscreen_size, player_viewport};
use pz_camera::logic::zoom_list::ZoomList;
use pz_camera::logic::zoom_state::ZoomState;
use support::driver::{CharacterOverrides, Driver, FrameInput};
use support::report::{check, skipped};
use support::trace::{Row, at_event, load_event, load_rows, load_walkpan_rows, mean_frame_seconds};

type Rows = BTreeMap<String, Vec<Row>>;

const WINDOW: (u32, u32) = (1280, 720);

/// The window pointer the stock's recorded pair `(mx, my)` was read from (P10: the pair's row is one up from the window pointer's), so the
/// camera's own sampling makes the recorded pair again.
fn window_pointer_of(
	mx: f32,
	my: f32,
) -> (f32, f32) {
	(mx, my + 1.0)
}

fn rows_or_skip() -> Option<Rows> {
	let rows = load_rows();
	if rows.is_none() {
		skipped("the golden camera trace is missing");
	}
	rows
}

fn tags_starting_with<'a>(
	rows: &'a Rows,
	prefix: &'a str,
) -> impl Iterator<Item = &'a String> {
	rows.keys().filter(move |tag| tag.starts_with(prefix))
}

fn driver_for(
	posts: &[&Row],
	options: CameraOptions,
) -> Driver {
	Driver::new(WINDOW, mean_frame_seconds(posts), CameraRules::FAITHFUL, options)
}

fn worst_difference(
	ours: (i32, i32),
	stock: (i32, i32),
) -> i32 {
	(ours.0 - stock.0).abs().max((ours.1 - stock.1).abs())
}

/// F1, F2, O2 over the eight follow legs: the offsets of the draw events equal the stock's, and a reader at the tick event sees the
/// offsets of the previous frame (the stock recentres after the tick).
#[test]
fn the_follow_legs_give_the_stock_offsets_at_draw_time_and_one_frame_old_at_the_tick_event() {
	let Some(rows) = rows_or_skip() else {
		return;
	};
	for tag in tags_starting_with(&rows, "f_") {
		let posts = at_event(&rows, tag, "post");
		let ticks = at_event(&rows, tag, "tick");
		let mut driver = driver_for(&posts, CameraOptions::default());
		let (mut frames, mut draw_exact, mut tick_exact, mut draw_worst, mut tick_worst) =
			(0, 0, 0, 0, 0);
		for (index, (post, tick)) in posts.iter().zip(&ticks).enumerate() {
			let frame = driver.frame(&FrameInput {
				now_ms: post.ms,
				place: (post.px, post.py, post.pz),
				..FrameInput::default()
			});
			let draw = worst_difference(frame.offsets, (post.ox, post.oy));
			draw_worst = draw_worst.max(draw);
			draw_exact += i32::from(draw == 0);
			if index > 0 {
				let lag = worst_difference(frame.previous_offsets, (tick.ox, tick.oy));
				tick_worst = tick_worst.max(lag);
				tick_exact += i32::from(lag == 0);
			}
			frames += 1;
		}
		let ok = draw_worst <= 1
			&& tick_worst <= 1
			&& draw_exact * 100 >= frames * 99
			&& tick_exact * 100 >= (frames - 1) * 99;
		assert!(
			check(
				&format!("F1 O2 {tag}"),
				ok,
				&format!(
					"{frames} frames: draw offsets exact in {draw_exact} (worst {draw_worst}), tick-event offsets exact in {tick_exact} (worst {tick_worst})"
				)
			),
			"{tag}"
		);
	}
}

fn overrides_for(
	tag: &str,
	row: &Row,
) -> CharacterOverrides {
	CharacterOverrides {
		climbing: tag == "m_headz",
		render_offset: row.render_offset,
		// Spec F4 (`d_enter_idle`): a car at rest raised the camera by 0.111 of a level.
		vehicle_body_level: (tag == "d_enter_idle").then_some(0.111),
		..CharacterOverrides::default()
	}
}

/// F3 to F8: stairs, a teleport, the head flag, the character's render offset, a car at rest, and the body states that move nothing.
#[test]
fn levels_render_offsets_stairs_and_a_car_at_rest_follow_the_stock_offsets() {
	let Some(rows) = rows_or_skip() else {
		return;
	};
	for tag in [
		"m_base",
		"m_headz",
		"m_offsety10",
		"m_offsety_m20",
		"m_sneak",
		"m_sit",
		"m_asleep",
		"s_stairs",
		"t_teleport",
		"d_enter_idle",
	] {
		let posts = at_event(&rows, tag, "post");
		let mut driver = driver_for(&posts, CameraOptions::default());
		let mut worst = 0;
		for post in &posts {
			let frame = driver.frame(&FrameInput {
				now_ms: post.ms,
				place: (post.px, post.py, post.pz),
				character: Some(overrides_for(tag, post)),
				..FrameInput::default()
			});
			worst = worst.max(worst_difference(frame.offsets, (post.ox, post.oy)));
		}
		assert!(
			check(
				&format!("F3 to F8 {tag}"),
				worst <= 1,
				&format!("{} frames, worst difference {worst}", posts.len())
			),
			"{tag}"
		);
	}
}

/// Z2, Z3, Z7: scrolls and zoom steps. The scroll is given in the frame in which the stock's target changes.
#[test]
fn scrolls_and_zoom_steps_match_the_stock_frame_by_frame() {
	let Some(rows) = rows_or_skip() else {
		return;
	};
	let tags = [
		"z_out1",
		"z_out2",
		"z_in1",
		"z_in2",
		"z_double",
		"zr_cap30",
		"zr_cap60",
		"zr_cap144",
		"zr_speed2",
		"zr_speed3",
		"w_up",
		"w_down",
		"w_down2",
		"w_up3_burst",
		"w_down3_burst",
		"w_down_far_end",
		"w_up_far_end",
		"k_tap_equal",
		"k_tap_minus",
		"k_hold_minus",
	];
	for tag in tags {
		let posts = at_event(&rows, tag, "post");
		let mut driver = driver_for(&posts, CameraOptions::default());
		driver.restore_zoom(posts[0].zoom, posts[0].tz);
		let (mut worst_zoom, mut wrong_targets) = (0.0f32, 0);
		let mut previous_target = posts[0].tz;
		for post in &posts {
			let steps =
				(post.tz - previous_target).signum() * f32::from(post.tz != previous_target);
			previous_target = post.tz;
			let frame = driver.frame(&FrameInput {
				now_ms: post.ms,
				place: (post.px, post.py, post.pz),
				wheel: -steps,
				..FrameInput::default()
			});
			worst_zoom = worst_zoom.max((frame.zoom - post.zoom).abs());
			wrong_targets += i32::from(frame.target_level != post.tz);
		}
		let ok = worst_zoom < 1e-3 && wrong_targets == 0;
		assert!(
			check(
				&format!("Z2 Z3 Z7 {tag}"),
				ok,
				&format!(
					"{} frames, largest zoom difference {worst_zoom:.5}, frames with another target {wrong_targets}",
					posts.len()
				)
			),
			"{tag}"
		);
	}
}

/// Z4: the automatic zoom's target and its slow walk, outdoors idle and running, indoors, and indoors while the aim pan grows.
#[test]
fn the_automatic_zoom_matches_the_stock() {
	let Some(rows) = rows_or_skip() else {
		return;
	};
	let options = CameraOptions {
		auto_zoom: true,
		..CameraOptions::default()
	};
	for tag in ["az_idle_out", "az_run_out", "az_idle_in", "az_in_aim"] {
		let posts = at_event(&rows, tag, "post");
		let mut driver = driver_for(&posts, options.clone());
		driver.restore_zoom(posts[0].zoom, posts[0].tz);
		let (mut worst_zoom, mut worst_target) = (0.0f32, 0.0f32);
		for (index, post) in posts.iter().enumerate() {
			let aim = posts[index.saturating_sub(1)].aim;
			let frame = driver.frame(&FrameInput {
				now_ms: post.ms,
				place: (post.px, post.py, post.pz),
				mouse: Some(window_pointer_of(post.mx, post.my)),
				character: Some(CharacterOverrides {
					indoors: tag.ends_with("_in") || tag == "az_in_aim",
					running: tag == "az_run_out",
					aiming: aim,
					..CharacterOverrides::default()
				}),
				..FrameInput::default()
			});
			worst_zoom = worst_zoom.max((frame.zoom - post.zoom).abs());
			worst_target = worst_target.max((frame.target_level - post.tz).abs());
		}
		let ok = worst_zoom < 0.02 && worst_target < 0.05;
		assert!(
			check(
				&format!("Z4 {tag}"),
				ok,
				&format!(
					"{} frames, largest zoom difference {worst_zoom:.4}, largest target difference {worst_target:.4}",
					posts.len()
				)
			),
			"{tag}"
		);
	}
}

/// Z8, Z9: after a resize the zoom is 1.0 and the reported zoom of a wider window is smaller; the off-screen picture is the viewport times it.
#[test]
fn a_resize_resets_the_zoom_and_the_reported_zoom_scales_with_the_window() {
	if rows_or_skip().is_none() {
		return;
	}
	for name in [
		"size_1600",
		"size_1600_out",
		"size_1600_in",
		"size_1920",
		"size_1920_out",
		"size_1920_in",
		"size_1024",
		"size_1024_out",
		"size_1024_in",
	] {
		let event = load_event(name).expect("the event is in the trace");
		let width = event["W"].as_u64().expect("W") as u32;
		let height = event["H"].as_u64().expect("H") as u32;
		let target = event["tz"].as_f64().expect("tz") as f32;
		let mut zoom = ZoomState::new(ZoomList::built_in(), 2.0);
		zoom.notice_window_size(WINDOW);
		zoom.notice_window_size((width, height));
		while zoom.target() != target {
			zoom.scroll(if target > zoom.target() {
				1
			} else {
				-1
			});
		}
		zoom.step(100.0);
		let viewport = player_viewport(0, 1, (width, height));
		let (offscreen_width, _) = offscreen_size(viewport, zoom.reported());
		let stock_zoom = event["zoom"].as_f64().expect("zoom") as f32;
		let stock_width = event["offW"].as_i64().expect("offW") as i32;
		let ok = (zoom.reported() - stock_zoom).abs() < 1e-5
			&& (offscreen_width - stock_width).abs() <= 1;
		assert!(
			check(
				&format!("Z8 Z9 {name}"),
				ok,
				&format!(
					"window {width} wide, target {target}: zoom {:.6} against {stock_zoom:.6}, picture {offscreen_width} wide against {stock_width}",
					zoom.reported()
				)
			),
			"{name}"
		);
	}
}

/// The offsets after a resize and a scroll equal the stock's within one unit (the tags `rs_*`).
#[test]
fn the_offsets_in_a_resized_window_match_the_stock() {
	let Some(rows) = rows_or_skip() else {
		return;
	};
	for tag in tags_starting_with(&rows, "rs_") {
		let size = tag.split('_').nth(1).expect("the size in the tag");
		let event = load_event(&format!("size_{size}")).expect("the event");
		let window =
			(event["W"].as_u64().expect("W") as u32, event["H"].as_u64().expect("H") as u32);
		let posts = at_event(&rows, tag, "post");
		let mut driver = driver_for(&posts, CameraOptions::default());
		driver.restore_zoom(1.0, 1.0);
		let wheel = if tag.ends_with("zout") {
			-1.0
		} else if tag.ends_with("zin") {
			1.0
		} else {
			0.0
		};
		let mut last = None;
		for (index, post) in posts.iter().enumerate() {
			if index == 0 {
				driver.frame(&FrameInput {
					now_ms: post.ms - 20.0,
					place: (post.px, post.py, post.pz),
					..FrameInput::default()
				});
				driver.resize(window);
			}
			last = Some(driver.frame(&FrameInput {
				now_ms: post.ms,
				place: (post.px, post.py, post.pz),
				wheel: if index == 1 {
					wheel
				} else {
					0.0
				},
				..FrameInput::default()
			}));
		}
		let post = posts[posts.len() - 1];
		let frame = last.expect("a frame");
		let worst = worst_difference(frame.offsets, (post.ox, post.oy));
		assert!(
			check(
				&format!("Z8 offsets {tag}"),
				worst <= 1,
				&format!(
					"window {window:?}, zoom {:.4} against {:.4}, worst offset difference {worst}",
					frame.zoom, post.zoom
				)
			),
			"{tag}"
		);
	}
}

/// The largest difference per frame the aim-pan replays allow, and the mean they must stay under: the stock's whole-millisecond clock is
/// replayed, but the update's time inside the frame is not recorded, so a frame can differ by a few units, and the frame in which the
/// aim input is released by a tenth of the pan.
const WORST_PAN_FRAME_UNITS: i32 = 20;
const MEAN_PAN_FRAME_UNITS: f64 = 1.0;

/// The bounds of the glide back from a pan of 1020 (see the test).
const PAUSED_GLIDE_WORST_UNITS: i32 = 80;
const PAUSED_GLIDE_MEAN_UNITS: f64 = 4.0;

fn replay_pan(
	rows: &Rows,
	tag: &str,
	options: CameraOptions,
	paused: bool,
) -> (i32, f64, (i32, i32), usize) {
	let posts = at_event(rows, tag, "post");
	let mut driver = driver_for(&posts, options);
	driver.restore_zoom(posts[0].zoom, posts[0].zoom);
	driver.restore_pan(posts[0].rx as f32, posts[0].ry as f32);
	let (mut worst, mut sum, mut last_mouse, mut last_pan) = (0, 0.0, None, (0, 0));
	for (index, post) in posts.iter().enumerate() {
		let mouse = window_pointer_of(post.mx, post.my);
		// The stock updates the pan before the aim input of this frame is read back: it moves by the previous frame's flag.
		let aiming = posts[index.saturating_sub(1)].aim;
		let frame = driver.frame(&FrameInput {
			now_ms: post.ms,
			place: (post.px, post.py, post.pz),
			character: Some(CharacterOverrides {
				aiming,
				..CharacterOverrides::default()
			}),
			mouse: (last_mouse != Some(mouse)).then_some(mouse),
			paused,
			..FrameInput::default()
		});
		last_mouse = Some(mouse);
		let difference = worst_difference(frame.pan, (post.rx, post.ry));
		worst = worst.max(difference);
		sum += f64::from(difference);
		last_pan = frame.pan;
	}
	(worst, sum / posts.len() as f64, last_pan, posts.len())
}

/// P3 with the player walking (golden run of `walkpan.lua`): the pan law equals the stock's frame by frame while the place moves, in every
/// leg where the stock's player aimed. The legs whose press an interface element took (the stock never aimed) and the tap legs (the same
/// capture left the stock never aiming for presses of any length) say nothing about the pan and are not compared.
#[test]
fn the_walking_aim_pan_matches_the_stock_frame_by_frame() {
	let Some(rows) = load_walkpan_rows() else {
		skipped("the golden walking aim trace is missing");
		return;
	};
	let aimed = |tag: &&String| at_event(&rows, tag, "post").iter().any(|row| row.aim);
	let legs: Vec<&String> = tags_starting_with(&rows, "w_").filter(aimed).collect();
	assert!(legs.len() >= 7, "{} legs where the stock aimed", legs.len());
	for tag in legs {
		let (worst, mean, last, frames) = replay_pan(&rows, tag, CameraOptions::default(), false);
		let ok = worst <= WORST_PAN_FRAME_UNITS && mean <= MEAN_PAN_FRAME_UNITS;
		assert!(
			check(
				&format!("P3 walking {tag}"),
				ok,
				&format!("{frames} frames, worst frame {worst}, mean {mean:.2}, last pan {last:?}")
			),
			"{tag}"
		);
	}
}

/// P3, P8, P9: the aim pan at every mouse position, zoom and frame rate of the suite, the dead zone, the right mouse button, and the
/// option off.
#[test]
fn the_aim_pan_matches_the_stock_frame_by_frame() {
	let Some(rows) = rows_or_skip() else {
		return;
	};
	for tag in rows
		.keys()
		.filter(|tag| (tag.starts_with("a_") && !tag.contains("off")) || tag.starts_with("ar_"))
	{
		let (worst, mean, last, frames) = replay_pan(&rows, tag, CameraOptions::default(), false);
		let ok = worst <= WORST_PAN_FRAME_UNITS && mean <= MEAN_PAN_FRAME_UNITS;
		assert!(
			check(
				&format!("P3 {tag}"),
				ok,
				&format!("{frames} frames, worst frame {worst}, mean {mean:.2}, last pan {last:?}")
			),
			"{tag}"
		);
	}
	for tag in ["a_off_right400", "a_off_right600"] {
		let options = CameraOptions {
			pan_while_aiming: false,
			..CameraOptions::default()
		};
		let (worst, _, _, frames) = replay_pan(&rows, tag, options, false);
		let stock_largest =
			at_event(&rows, tag, "post").iter().map(|r| r.rx.abs()).max().unwrap_or(0);
		assert!(
			check(
				&format!("P8 {tag}"),
				worst <= 1 && stock_largest <= 1,
				&format!(
					"{frames} frames, worst frame {worst}, the stock's largest pan {stock_largest}"
				)
			),
			"{tag}"
		);
	}
}

/// P5: the aim pan needs a running game, so a pan at 1028 glides back to the centre while paused.
#[test]
fn a_paused_game_skips_the_aim_pan_and_the_pan_glides_back() {
	let Some(rows) = rows_or_skip() else {
		return;
	};
	let (worst, mean, last, frames) =
		replay_pan(&rows, "pa_aim_paused", CameraOptions::default(), true);
	// The glide starts at 1020: the stock's clock reads the update's own millisecond, the trace the later one of the draw event, so one
	// step differs by up to a sixth of a millisecond over 16.7, and 6 percent of a step of 110 units is 7; the bounds below are that, summed over a few frames.
	let ok = worst <= PAUSED_GLIDE_WORST_UNITS && mean <= PAUSED_GLIDE_MEAN_UNITS && last == (0, 0);
	assert!(
		check(
			"P5 pa_aim_paused",
			ok,
			&format!("{frames} frames, worst frame {worst}, mean {mean:.2}, last pan {last:?}")
		),
		"pa_aim_paused"
	);
}

/// P4: the pan key holds the pan at its own target with the aim input also held, and works while paused. The pan after 240 frames is the
/// stock's within the larger of 8 units and 1 percent (the checker's bound).
#[test]
fn the_pan_key_beats_the_aim_pan_and_works_while_paused() {
	let Some(rows) = rows_or_skip() else {
		return;
	};
	for (tag, mouse, paused, aiming) in [
		("pa_pankey_paused", (1100.0, 499.0), true, false),
		("pa_pankey_run", (1100.0, 499.0), false, false),
		("pa_both", (1240.0, 360.0), false, true),
	] {
		let posts = at_event(&rows, tag, "render");
		let stock = posts.iter().map(|r| r.rx).max_by_key(|rx| rx.abs()).expect("rows");
		let mut driver = driver_for(&posts, CameraOptions::default());
		driver.bind_pan_key();
		driver.restore_zoom(posts[0].zoom, posts[0].zoom);
		let mut frame = None;
		for index in 0..240 {
			frame = Some(driver.frame(&FrameInput {
				now_ms: posts[0].ms + f64::from(index) * (1000.0 / 60.0),
				place: (posts[0].px, posts[0].py, posts[0].pz),
				character: Some(CharacterOverrides {
					aiming,
					..CharacterOverrides::default()
				}),
				mouse: (index == 0).then_some(mouse),
				pan_key: Some(true),
				paused,
				..FrameInput::default()
			}));
		}
		let ours = frame.expect("a frame").pan.0;
		let allowed = 8.0f64.max(0.01 * f64::from(stock.abs()));
		let ok = f64::from((ours - stock).abs()) <= allowed;
		assert!(
			check(
				&format!("P4 {tag}"),
				ok,
				&format!(
					"pan {ours} after 240 frames against the stock's {stock} (allowed {allowed:.0})"
				)
			),
			"{tag}"
		);
	}
}
