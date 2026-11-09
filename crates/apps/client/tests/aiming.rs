//! Aiming through the client's `Play`: the right button held and the mouse at known window points, as the stock's aim stretches had it
//! (`aim.lua`: the mouse at (900, 360) and at (640, 100) of a 1280 by 720 window, zoom 1, the aim key held, the player at the field's centre).
//! The body turns to the direction the stock gave (-28.99 degrees to the right of the player, -135 above it) at the turn rate of the player,
//! without spinning, with no NaN and no stall, and the strafe speeds are the stock's (client-rates G5). Needs the local install; says so and
//! passes without.

use std::time::Duration;

use clap::Parser;
use pz_camera::logic::actions::HeldGaitKeys;
use pz_camera::logic::aim_point::{AIM_ORIGIN_HEIGHT, MouseView, mouse_world_point};
use pz_camera::logic::camera::HeldDirections;
use pz_camera::logic::pointer::game_pointer;
use pz_camera::logic::view_geometry::Viewport;
use pz_client::args::Args;
use pz_client::play::{self, CameraFacts, Play, PlayInput};
use pz_core::local_config::oracle_install;
use pz_render_shared::projection::{Camera, FollowedPosition};

const TICK: Duration = Duration::from_nanos(16_666_667);
const WINDOW: (u32, u32) = (1280, 720);
/// The place of the stock's aim stretches: the centre of the open field.
const CENTRE: (f64, f64) = (10628.5, 9278.5);
/// The direction the stock gave the standing aiming player with the mouse at (900, 360): the golden's `ang` of the idle aim state.
const RIGHT_DEGREES: f64 = -28.996;
const UP_DEGREES: f64 = -135.0;
/// The stock's direction for the same mouse and place differs by up to 0.35 degrees between runs (the aim origin sits a pixel or two higher or
/// lower with the pose), so the facing is checked to half a degree.
const FACING_WITHIN_DEGREES: f64 = 0.5;
/// A turn of up to 180 degrees takes 0.4 s with the steady rate (client-rates T1), and longer by the turning clips of the animation (the stock's
/// aim turn of 100 degrees took 40 updates), so the body must arrive within a second.
const ARRIVES_WITHIN_UPDATES: usize = 60;

fn start(animated: bool) -> Option<Box<dyn Play>> {
	oracle_install().ok()?;
	let mut arguments = vec!["pz-client", "--single-player"];
	if !animated {
		arguments.push("--no-animation");
	}
	let run = Args::try_parse_from(arguments).ok()?.into_run().ok()?;
	let mut game = play::start(
		&run,
		FollowedPosition {
			x: CENTRE.0,
			y: CENTRE.1,
			level: 0.0,
		},
	)
	.ok()??;
	for _ in 0..30 {
		game.step(PlayInput {
			elapsed: TICK,
			..PlayInput::default()
		});
	}
	Some(game)
}

fn place(game: &dyn Play) -> (f64, f64) {
	let summary = game.summary();
	let at = summary["player"].as_array().expect("a player");
	(at[0].as_f64().expect("x"), at[1].as_f64().expect("y"))
}

/// What the camera's mouse point comes to for a mouse at `mouse` while the camera is centred on `at` (the camera follows the player, so the
/// pan is nothing inside the dead zone of both points).
fn aim_point(
	at: (f64, f64),
	mouse: (f32, f32),
) -> (f64, f64) {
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
	let view = MouseView {
		offsets: (camera.offset_x as i32, camera.offset_y as i32),
		zoom: 1.0,
		viewport: Viewport {
			left: 0,
			top: 0,
			width: WINDOW.0 as i32,
			height: WINDOW.1 as i32,
		},
		level: 0.0,
	};
	mouse_world_point(&view, game_pointer(mouse, WINDOW, false), AIM_ORIGIN_HEIGHT)
}

fn keys(
	up: bool,
	down: bool,
	left: bool,
	right: bool,
) -> HeldDirections {
	HeldDirections {
		up,
		down,
		left,
		right,
	}
}

/// One update with the right button held and the mouse at `mouse`, and `held` keys; the facing and body angle the picture draws, in degrees.
fn aim_step(
	game: &mut Box<dyn Play>,
	mouse: (f32, f32),
	held: HeldDirections,
	gait: HeldGaitKeys,
) -> (f64, f64) {
	let point = aim_point(place(game.as_ref()), mouse);
	let shown = game
		.step(PlayInput {
			held,
			gait,
			elapsed: TICK,
			camera: CameraFacts {
				aiming: true,
				aim_point: Some(point),
				zoom: 1.0,
				..CameraFacts::default()
			},
		})
		.expect("the player is placed");
	let body = game.played_body().and_then(|body| body.angle).expect("a body angle");
	(shown.shown_facing().to_degrees(), f64::from(body).to_degrees())
}

fn shortest(
	from: f64,
	to: f64,
) -> f64 {
	(to - from + 540.0).rem_euclid(360.0) - 180.0
}

fn turn_to_mouse(
	animated: bool,
	mouse: (f32, f32),
	wanted_degrees: f64,
) {
	let Some(mut game) = start(animated) else {
		eprintln!("skipped: no local install");
		return;
	};
	let mut last_body = None;
	let mut arrived_at = None;
	for update in 0..90 {
		let (facing, body) =
			aim_step(&mut game, mouse, HeldDirections::default(), HeldGaitKeys::default());
		assert!(facing.is_finite() && body.is_finite(), "update {update}");
		// the picture blends the facing between the last two updates, so the first updates show part of the way
		if update >= 3 {
			assert!(
				shortest(facing, wanted_degrees).abs() < FACING_WITHIN_DEGREES,
				"update {update}: facing {facing}"
			);
		}
		if let Some(last) = last_body {
			assert!(shortest(last, body).abs() <= 9.01, "update {update}: spun {last} to {body}");
		}
		last_body = Some(body);
		if arrived_at.is_none() && shortest(body, wanted_degrees).abs() < 1.0 {
			arrived_at = Some(update);
		}
	}
	let arrived_at = arrived_at.expect("the body reached the aim");
	assert!(arrived_at <= ARRIVES_WITHIN_UPDATES, "arrived at update {arrived_at}");
	println!("animated {animated}, mouse {mouse:?}: the body arrived at update {arrived_at}");
}

#[test]
fn the_body_turns_to_the_mouse_on_the_right_without_animation() {
	turn_to_mouse(false, (900.0, 360.0), RIGHT_DEGREES);
}

#[test]
fn the_body_turns_to_the_mouse_on_the_right_with_animation() {
	turn_to_mouse(true, (900.0, 360.0), RIGHT_DEGREES);
}

#[test]
fn the_body_turns_to_the_mouse_above_without_animation() {
	turn_to_mouse(false, (640.0, 100.0), UP_DEGREES);
}

#[test]
fn the_body_turns_to_the_mouse_above_with_animation() {
	turn_to_mouse(true, (640.0, 100.0), UP_DEGREES);
}

/// How far a strafe speed may be from the stock's measured one: 3 percent for the table the player moves by without the animation (the stock's
/// aiming grid, whose rows are 5 to 6 degrees apart where the speed falls 7 percent between two of them, so a key 16.55 degrees off the facing
/// is interpolated), 4 percent for the clips' own travel with it. The stock's measured steps are rounded to its 32-bit float places (1/1024 tile
/// at the capture's coordinates); the clips' true travel is 1.0205 against 0.9944 toward or away and 0.7212 against 0.7458 across, 2.6 and 3.3
/// percent apart (the animation plugin's `tests/aim_stock_motion.rs`).
fn speed_tolerance(animated: bool) -> f64 {
	if animated {
		0.04
	} else {
		0.03
	}
}

/// The speed of the keys `held` over a second of steady strafing with the mouse at `mouse`.
fn strafe_speed(
	animated: bool,
	mouse: (f32, f32),
	held: HeldDirections,
	gait: HeldGaitKeys,
) -> Option<f64> {
	let mut game = start(animated)?;
	for _ in 0..60 {
		aim_step(&mut game, mouse, HeldDirections::default(), HeldGaitKeys::default());
	}
	for _ in 0..90 {
		aim_step(&mut game, mouse, held, gait);
	}
	let from = place(game.as_ref());
	for _ in 0..60 {
		aim_step(&mut game, mouse, held, gait);
	}
	let to = place(game.as_ref());
	Some((to.0 - from.0).hypot(to.1 - from.1))
}

/// Client-rates G5: the stock walked 0.9944 toward the mouse above the player and 0.7458 across, with the run key or without; the second is
/// the distance in a second.
#[test]
fn the_strafe_speeds_above_are_the_stocks() {
	let run = HeldGaitKeys {
		run: true,
		sprint: true,
		..HeldGaitKeys::default()
	};
	for animated in [false, true] {
		for (held, wanted, name) in [
			(keys(true, false, false, false), 0.9944, "toward"),
			(keys(false, true, false, false), 0.9944, "away"),
			(keys(false, false, true, false), 0.7458, "across left"),
			(keys(false, false, false, true), 0.7458, "across right"),
		] {
			for gait in [HeldGaitKeys::default(), run] {
				let Some(got) = strafe_speed(animated, (640.0, 100.0), held, gait) else {
					eprintln!("skipped: no local install");
					return;
				};
				assert!(
					(got - wanted).abs() / wanted < speed_tolerance(animated),
					"animated {animated}, {name}, run {}: {got:.4} against {wanted}",
					gait.run
				);
			}
		}
	}
}

/// Client-rates G5, player-aiming AIM-S7: with the mouse to the right the facing is -28.45 degrees (the pointer pair of camera P10 at the
/// aim origin's height) and the stock's keys are exactly 16.55 and 73.45 degrees off it: 0.9153 toward and 0.7457 across.
#[test]
fn the_strafe_speeds_to_the_right_are_the_stocks() {
	for animated in [false, true] {
		for (held, wanted, name) in [
			(keys(false, false, false, true), 0.9153, "toward"),
			(keys(false, true, false, false), 0.7457, "across"),
		] {
			let Some(got) = strafe_speed(animated, (900.0, 360.0), held, HeldGaitKeys::default())
			else {
				eprintln!("skipped: no local install");
				return;
			};
			assert!(
				(got - wanted).abs() / wanted < speed_tolerance(animated),
				"animated {animated}, {name}: {got:.4} against {wanted}"
			);
		}
	}
}

/// Letting go of the aim hands the facing back to the keys at once, and the player keeps moving (no stall).
#[test]
fn releasing_the_aim_returns_the_facing_to_the_keys() {
	let Some(mut game) = start(false) else {
		eprintln!("skipped: no local install");
		return;
	};
	let right = keys(false, false, false, true);
	for _ in 0..60 {
		aim_step(&mut game, (640.0, 100.0), right, HeldGaitKeys::default());
	}
	let mut before = place(game.as_ref());
	let mut still = 0;
	for update in 0..90 {
		let shown = game
			.step(PlayInput {
				held: right,
				elapsed: TICK,
				..PlayInput::default()
			})
			.expect("placed");
		let now = place(game.as_ref());
		if (now.0 - before.0).hypot(now.1 - before.1) < 1e-9 {
			still += 1;
		}
		before = now;
		if update >= 3 {
			assert!(shortest(shown.shown_facing().to_degrees(), -45.0).abs() < 0.5);
		}
	}
	assert!(still < 20, "{still} updates without a step after the aim ended");
}

/// The steady speed of the keys `held` with the aim input `aiming` and the mouse at `mouse` (so a mouse point is given whether or not the
/// button is down: it must not matter without the button).
fn speed_with_input(
	animated: bool,
	aiming: bool,
	mouse: (f32, f32),
	held: HeldDirections,
	gait: HeldGaitKeys,
) -> Option<f64> {
	let mut game = start(animated)?;
	let step = |game: &mut Box<dyn Play>, held: HeldDirections| {
		let point = aim_point(place(game.as_ref()), mouse);
		game.step(PlayInput {
			held,
			gait,
			elapsed: TICK,
			camera: CameraFacts {
				aiming,
				aim_point: Some(point),
				zoom: 1.0,
				..CameraFacts::default()
			},
		});
	};
	for _ in 0..60 {
		step(&mut game, HeldDirections::default());
	}
	for _ in 0..120 {
		step(&mut game, held);
	}
	let from = place(game.as_ref());
	for _ in 0..60 {
		step(&mut game, held);
	}
	let to = place(game.as_ref());
	Some((to.0 - from.0).hypot(to.1 - from.1))
}

/// With no aim input the player moves at the gait's speed whatever the mouse is over and whichever way the keys go: walking 2.168 and
/// running 4.219 squares a second (client-rates G2), with and without the animation.
#[test]
fn without_the_aim_input_the_speed_is_the_gait_speed_whatever_the_mouse_does() {
	let run = HeldGaitKeys {
		run: true,
		..HeldGaitKeys::default()
	};
	for animated in [false, true] {
		for mouse in [(640.0, 100.0), (900.0, 360.0), (100.0, 700.0)] {
			for (held, name) in [
				(keys(true, false, false, false), "north-west"),
				(keys(false, false, false, true), "north-east"),
				(keys(false, true, false, false), "south-east"),
			] {
				for (gait, wanted) in [(HeldGaitKeys::default(), 2.168), (run, 4.219)] {
					let Some(got) = speed_with_input(animated, false, mouse, held, gait) else {
						eprintln!("skipped: no local install");
						return;
					};
					assert!(
						(got - wanted).abs() / wanted < 0.03,
						"animated {animated}, mouse {mouse:?}, {name}, run {}: {got:.4} against {wanted}",
						gait.run
					);
				}
			}
		}
	}
}

/// The strafe speed at 0, 45, 90, 135 and 180 degrees between the keys and the facing (the mouse above the player, screen-up, north-west on
/// the ground): printed, with the stock's measured rows at 0, 90 and 180. The angles in between are straight lines between the measured
/// rows (unconfirmed).
#[test]
fn the_strafe_speed_by_angle_between_the_keys_and_the_facing() {
	// facing north-west (-135 degrees); keys: north-west 0, north 45, north-east 90, east 135, south-east 180 degrees off
	let cases = [
		(keys(true, false, false, false), 0.0, Some(0.9944)),
		(keys(true, false, false, true), 45.0, None),
		(keys(false, false, false, true), 90.0, Some(0.7458)),
		(keys(false, true, false, true), 135.0, None),
		(keys(false, true, false, false), 180.0, Some(0.9944)),
	];
	for animated in [false, true] {
		for (held, degrees, stock) in cases {
			let Some(got) = strafe_speed(animated, (640.0, 100.0), held, HeldGaitKeys::default())
			else {
				eprintln!("skipped: no local install");
				return;
			};
			println!(
				"animated {animated}, {degrees:>5.0} degrees off the facing: {got:.4} squares a second (stock {})",
				stock.map_or("not measured".to_owned(), |s| format!("{s}"))
			);
			if let Some(stock) = stock {
				assert!(
					(got - stock).abs() / stock < speed_tolerance(animated),
					"{degrees}: {got} against {stock}"
				);
			}
		}
	}
}
