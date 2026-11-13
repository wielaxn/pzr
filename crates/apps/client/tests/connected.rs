//! A client connected to a server plays its own player: the keys walk it through the squares of the install's map (a house wall stops it),
//! the animation gives it a pose, and the session reports to the server the place the client simulated. The server is the net plugin's
//! host on a thread of the test, serving the recorded content; the client is driven frame by frame with no window. Skipped, with a
//! message, without the local install or the recorded content.

use std::net::{Ipv4Addr, SocketAddr, SocketAddrV4};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use pz_camera::logic::actions::HeldGaitKeys;
use pz_camera::logic::camera::HeldDirections;
use pz_client::args::Args;
use pz_client::play::{self, CameraFacts, Play, PlayInput, PlayedPlace};
use pz_collision::{CollisionView, TerrainCollision};
use pz_core::local_config::{oracle_install, repo_root};
use pz_net::ecs::components::{ClientAddress, PlayerPosition};
use pz_net::replay_content::default_directory;
use pz_net::server::ServerEventKind;
use pz_net::{ReplayContent, ServerHost, ServerOptions};
use pz_render_shared::projection::FollowedPosition;
use pz_world::{ErosionSetup, SquareArea, Terrain, WorldBuilder, WorldLoad, WorldRecipe};

const TICK: Duration = Duration::from_nanos(16_666_667);
/// How long the login may take.
const LOGIN_TIME: Duration = Duration::from_secs(20);
/// How far from the spawn a wall is looked for along each axis.
const SCAN_TILES: i32 = 40;
/// A wall nearer than this is not walked at (the walk needs a run-up).
const LEAST_RUN_UP: i32 = 4;
/// The part of a square, from its west or north edge, that counts as the middle of a lane.
const LANE_MIDDLE: (f64, f64) = (0.25, 0.75);
/// The legs of the wall scan.
const LEGS: usize = 4;
/// The run: the distance it covers, the free ground it needs, and the updates it must beat (a walk needs about 120 for four squares).
const RUN_DISTANCE: f64 = 4.0;
const RUN_TILES: i32 = 6;
const RUN_LIMIT: usize = 200;
const RUN_FASTER_THAN: usize = 100;
/// The player stops this far short of a wall's line when walking straight at it (client-rates O4: 0.428 to 0.499).
const STOP_GAP: std::ops::RangeInclusive<f64> = 0.42..=0.5;

type SharedPlace = Arc<Mutex<Option<(f32, f32, f32)>>>;

/// A server on a free loopback port, run on a thread of this test, that publishes the place its client last reported.
struct LocalServer {
	address: SocketAddrV4,
	stop: Arc<AtomicBool>,
	reported: SharedPlace,
	/// The packets the server could not read or did not expect, as it told them.
	problems: Arc<Mutex<Vec<ServerEventKind>>>,
	thread: Option<std::thread::JoinHandle<()>>,
}

impl LocalServer {
	fn start() -> Option<LocalServer> {
		let content = ReplayContent::load(&default_directory()).ok()?;
		let local = SocketAddrV4::new(Ipv4Addr::LOCALHOST, 0);
		let (mut host, address) =
			ServerHost::listen(ServerOptions::new(local, 1), Box::new(content), local).ok()?;
		let SocketAddr::V4(address) = address else {
			return None;
		};
		let stop = Arc::new(AtomicBool::new(false));
		let reported: SharedPlace = Arc::default();
		let problems: Arc<Mutex<Vec<ServerEventKind>>> = Arc::default();
		let (stopped, published, noted) = (stop.clone(), reported.clone(), problems.clone());
		let thread = std::thread::spawn(move || {
			while !stopped.load(Ordering::Relaxed) {
				if host.step_socket() == 0 {
					std::thread::sleep(Duration::from_millis(1));
				}
				while let Some(event) = host.pop_event() {
					if matches!(
						event.kind,
						ServerEventKind::DecodeError { .. } | ServerEventKind::Unexpected { .. }
					) {
						noted.lock().expect("the problems").push(event.kind);
					}
				}
				let mut query = host.runner().world.query::<(&ClientAddress, &PlayerPosition)>();
				if let Some((_, position)) = query.iter().next() {
					*published.lock().expect("the place") = position.0;
				}
			}
		});
		Some(LocalServer {
			address,
			stop,
			reported,
			problems,
			thread: Some(thread),
		})
	}

	fn problems(&self) -> Vec<ServerEventKind> {
		self.problems.lock().expect("the problems").clone()
	}

	fn reported(&self) -> Option<(f32, f32, f32)> {
		*self.reported.lock().expect("the place")
	}
}

impl Drop for LocalServer {
	fn drop(&mut self) {
		self.stop.store(true, Ordering::Relaxed);
		if let Some(thread) = self.thread.take() {
			let _ = thread.join();
		}
	}
}

/// The four directions a wall is looked for in, with the keys that walk them (E is S+D, S is S+A, W is W+A, N is W+D).
#[derive(Debug, Clone, Copy)]
struct Heading {
	step: (i32, i32),
	keys: (bool, bool, bool, bool),
}

const HEADINGS: [Heading; 4] = [
	Heading {
		step: (1, 0),
		keys: (false, true, false, true),
	},
	Heading {
		step: (0, 1),
		keys: (false, true, true, false),
	},
	Heading {
		step: (-1, 0),
		keys: (true, false, true, false),
	},
	Heading {
		step: (0, -1),
		keys: (true, false, false, true),
	},
];

impl Heading {
	fn held(self) -> HeldDirections {
		HeldDirections {
			up: self.keys.0,
			down: self.keys.1,
			left: self.keys.2,
			right: self.keys.3,
		}
	}
}

/// A wall straight ahead: the heading, and how far from the start tile it is.
#[derive(Debug, Clone, Copy)]
struct WallAhead {
	heading: Heading,
	tiles: i32,
	/// The coordinate of the wall's line along the heading.
	line: f64,
}

/// The map round `at`, made from the install the way the client makes its own.
fn map_round(at: (f64, f64)) -> Option<Terrain> {
	let install = oracle_install().ok()?;
	let mut map =
		WorldBuilder::build(WorldRecipe::new(&install, ErosionSetup::default_in(&repo_root())))
			.ok()?;
	map.ensure_area(SquareArea::around(at.0 as i32, at.1 as i32, SCAN_TILES + 8));
	Some(Terrain::new(map))
}

/// The first wall (an edge that blocks, or a square that does) along `heading` from the square `at` stands on, within `SCAN_TILES`.
fn wall_along(
	terrain: &Terrain,
	at: (f64, f64),
	heading: Heading,
) -> Option<WallAhead> {
	let world = terrain.view();
	let view = TerrainCollision::new(&*world, 0);
	let mut here = (at.0.floor() as i32, at.1.floor() as i32);
	for tiles in 1..=SCAN_TILES {
		let next = (here.0 + heading.step.0, here.1 + heading.step.1);
		if view.edge_blocker(here, next).is_some() || view.square_blocked(next) {
			let line = if heading.step.0 + heading.step.1 > 0 {
				f64::from(next.0 * heading.step.0.abs() + next.1 * heading.step.1.abs())
			} else {
				f64::from(here.0 * heading.step.0.abs() + here.1 * heading.step.1.abs())
			};
			return Some(WallAhead {
				heading,
				tiles,
				line,
			});
		}
		here = next;
	}
	None
}

/// Whether `at` is in the middle of the lane `heading` runs along: a player near the edge of its square brushes the neighbours' walls,
/// which a scan of the player's own column does not see.
fn mid_lane(
	heading: Heading,
	at: (f64, f64),
) -> bool {
	let across = if heading.step.0 == 0 {
		at.0
	} else {
		at.1
	};
	(LANE_MIDDLE.0..=LANE_MIDDLE.1).contains(&across.rem_euclid(1.0))
}

/// The nearest wall along the four axes that leaves a run-up.
fn nearest_wall_ahead(
	terrain: &Terrain,
	at: (f64, f64),
) -> Option<WallAhead> {
	HEADINGS
		.into_iter()
		.filter(|heading| mid_lane(*heading, at))
		.filter_map(|heading| wall_along(terrain, at, heading))
		.filter(|wall| wall.tiles > LEAST_RUN_UP)
		.min_by_key(|wall| wall.tiles)
}

/// The coordinate along the heading.
fn along(
	heading: Heading,
	place: (f64, f64),
) -> f64 {
	place.0 * f64::from(heading.step.0.abs()) + place.1 * f64::from(heading.step.1.abs())
}

/// A connected client on the server, or `None` with a message when there is no install or no recorded content.
struct Session {
	game: Box<dyn Play>,
	server: LocalServer,
	shown: Option<PlayedPlace>,
}

impl Session {
	fn start(extra: &[&str]) -> Option<Session> {
		if oracle_install().is_err() {
			eprintln!("skipped: no local install");
			return None;
		}
		let Some(server) = LocalServer::start() else {
			eprintln!("skipped: no recorded content");
			return None;
		};
		let address = server.address.to_string();
		let mut arguments = vec!["pz-client", "pzr", "connect", address.as_str()];
		arguments.extend_from_slice(extra);
		let run = Args::try_parse_from(arguments)
			.expect("the arguments parse")
			.into_run()
			.expect("a run");
		let at = FollowedPosition {
			x: 0.0,
			y: 0.0,
			level: 0.0,
		};
		let game = play::start(&run, at).expect("the game starts").expect("a connected game");
		let mut session = Session {
			game,
			server,
			shown: None,
		};
		session.log_in();
		Some(session)
	}

	fn press(
		&mut self,
		held: HeldDirections,
		gait: HeldGaitKeys,
	) {
		let shown = self.game.step(PlayInput {
			held,
			gait,
			elapsed: TICK,
			camera: CameraFacts::default(),
		});
		self.shown = shown.or(self.shown);
		std::thread::sleep(Duration::from_micros(500));
	}

	fn log_in(&mut self) {
		let begun = Instant::now();
		while self.game.summary()["phase"] != "InWorld" || self.shown.is_none() {
			assert!(
				begun.elapsed() < LOGIN_TIME,
				"the login did not finish: {}",
				self.game.summary()
			);
			self.press(HeldDirections::default(), HeldGaitKeys::default());
		}
	}

	/// Where the session says the player stands (what it reports to the server).
	fn session_place(&self) -> (f64, f64) {
		let summary = self.game.summary();
		let place = summary["player"].as_array().expect("the player stands somewhere");
		(place[0].as_f64().expect("x"), place[1].as_f64().expect("y"))
	}

	/// Where the simulation stands (what the picture follows).
	fn simulated_place(&self) -> (f64, f64) {
		let current = self.shown.expect("a frame was played").places.current;
		(current.x, current.y)
	}

	/// Lets real time pass, standing, so the updates reach the server.
	fn settle(&mut self) {
		for _ in 0..300 {
			self.press(HeldDirections::default(), HeldGaitKeys::default());
		}
	}
}

/// The player walks at the nearest wall straight ahead of the place the server gave it and stops about half a tile short of the wall's
/// line, as in a single-player game; the session reports the simulated place (to the last bit), and the server holds it.
#[test]
fn a_connected_player_walks_into_a_house_wall_and_stops() {
	let Some(mut session) = Session::start(&[]) else {
		return;
	};
	session.settle();
	let start = session.session_place();
	let Some(terrain) = map_round(start) else {
		return;
	};
	let wall = nearest_wall_ahead(&terrain, start).expect("a wall within 40 tiles on an axis");
	println!("start {start:?}, wall {wall:?}");
	let steps = (f64::from(wall.tiles + 6) / 2.1 * 60.0) as usize;
	for _ in 0..steps {
		session.press(wall.heading.held(), HeldGaitKeys::default());
	}
	let end = session.simulated_place();
	let gap = (wall.line - along(wall.heading, end)).abs();
	println!("stopped {gap:.3} from the wall's line at {end:?}");
	assert!(STOP_GAP.contains(&gap), "stopped {gap} from the wall at {end:?}");
	assert_eq!(session.session_place(), end, "the session reports the place the client simulated");
	// the keys are held on: the player stays where it stopped
	for _ in 0..90 {
		session.press(wall.heading.held(), HeldGaitKeys::default());
	}
	assert_eq!(session.simulated_place(), end, "it stays");
	session.settle();
	let (x, y, _) = session.server.reported().expect("the server holds the player's place");
	assert!(
		(f64::from(x) - end.0).abs() < 0.01,
		"the server holds x {x}, the player stands at {end:?}"
	);
	assert!(
		(f64::from(y) - end.1).abs() < 0.01,
		"the server holds y {y}, the player stands at {end:?}"
	);
	assert_eq!(session.server.problems(), Vec::new(), "the server read every packet of the walk");
	session.game.finish();
}

/// The scan of the real map: the player walks from wall to wall, four legs, each at the nearest wall straight ahead of where the last
/// stopped it (the squares between are free, the wall is an edge or a solid square of the install's map), walking and running; the player
/// is never beyond a wall's line; at least two legs stop 0.3 to 0.5 short of it (a leg that a turn or a corner bent off its lane
/// stops at something else).
#[test]
fn a_connected_player_stops_at_every_wall_it_walks_at() {
	let Some(mut session) = Session::start(&[]) else {
		return;
	};
	session.settle();
	let Some(terrain) = map_round(session.session_place()) else {
		return;
	};
	let mut stops = 0;
	for leg in 0..LEGS {
		let here = session.simulated_place();
		let Some(wall) = nearest_wall_ahead(&terrain, here) else {
			break;
		};
		let gait = HeldGaitKeys {
			run: leg % 2 == 1,
			..HeldGaitKeys::default()
		};
		let steps = (f64::from(wall.tiles + 6) / 2.1 * 60.0) as usize;
		for _ in 0..steps {
			session.press(wall.heading.held(), gait);
		}
		let end = session.simulated_place();
		let side = along(wall.heading, end) - wall.line;
		let beyond = side * f64::from(wall.heading.step.0 + wall.heading.step.1) > 0.0;
		println!(
			"leg {leg}: from {here:?} {:?} {} tiles to the wall, stopped {:.3} short at {end:?}",
			wall.heading.step,
			wall.tiles,
			side.abs()
		);
		assert!(!beyond, "leg {leg}: the player is beyond the wall's line at {end:?}");
		// a leg that a turn or a corner bent off its lane stops at something else; it must not have got through the wall either
		if (0.3..=0.5).contains(&side.abs()) {
			stops += 1;
		}
		assert_eq!(
			session.session_place(),
			end,
			"leg {leg}: the session reports the simulated place"
		);
		// step away from the wall before the next leg is chosen
		for _ in 0..30 {
			session.press(HeldDirections::default(), HeldGaitKeys::default());
		}
	}
	assert!(stops >= 2, "only {stops} legs ended 0.3 to 0.5 short of the wall they walked at");
	session.game.finish();
}

/// The animation plugin gives the connected player a pose, and `--no-animation` takes it away without taking the collision.
#[test]
fn a_connected_player_has_a_pose_unless_animation_is_off() {
	let Some(mut animated) = Session::start(&[]) else {
		return;
	};
	for _ in 0..30 {
		animated.press(HeldDirections::default(), HeldGaitKeys::default());
	}
	let body = animated.game.played_body().expect("a body is played");
	assert!(body.pose.is_some(), "the animation gave the player a pose");
	assert!(body.angle.is_some());
	animated.game.finish();
	drop(animated);
	let Some(mut plain) = Session::start(&["--no-animation"]) else {
		return;
	};
	for _ in 0..30 {
		plain.press(HeldDirections::default(), HeldGaitKeys::default());
	}
	let body = plain.game.played_body().expect("a body is played");
	assert!(body.pose.is_none(), "no animation, no pose");
	plain.game.finish();
}

/// Running covers the ground faster than walking: four squares take under 100 updates with the run key down (a walk needs about 120 with
/// its start-up), on the longest free axis from the spawn.
#[test]
fn the_run_key_runs_a_connected_player() {
	let Some(mut session) = Session::start(&[]) else {
		return;
	};
	session.settle();
	let start = session.simulated_place();
	let Some(terrain) = map_round(start) else {
		return;
	};
	let free_tiles = |heading: Heading| {
		wall_along(&terrain, start, heading).map_or(SCAN_TILES, |wall| wall.tiles)
	};
	let heading =
		HEADINGS.into_iter().max_by_key(|heading| free_tiles(*heading)).expect("headings");
	assert!(free_tiles(heading) >= RUN_TILES, "no free run of {RUN_TILES} tiles on an axis");
	let mut updates = 0;
	loop {
		session.press(
			heading.held(),
			HeldGaitKeys {
				run: true,
				run_pressed: updates == 0,
				..HeldGaitKeys::default()
			},
		);
		updates += 1;
		let here = session.simulated_place();
		if (here.0 - start.0).hypot(here.1 - start.1) >= RUN_DISTANCE || updates >= RUN_LIMIT {
			break;
		}
	}
	println!("four squares took {updates} updates running");
	assert!(updates < RUN_FASTER_THAN, "four squares took {updates} updates");
	session.game.finish();
}

/// `--position-log` works in a connected game: a header, one line for each update with rising numbers, the last place the session's, the
/// stop at the wall told as a blocked side, and the end line.
#[test]
fn a_connected_game_writes_the_position_log() {
	let folder = std::env::temp_dir().join(format!("pzr-connected-log-{}", std::process::id()));
	std::fs::create_dir_all(&folder).expect("a scratch folder");
	let path = folder.join("positions.jsonl");
	let Some(mut session) = Session::start(&["--position-log", path.to_str().expect("a path")])
	else {
		return;
	};
	session.settle();
	let start = session.session_place();
	let Some(terrain) = map_round(start) else {
		return;
	};
	let wall = nearest_wall_ahead(&terrain, start).expect("a wall within 40 tiles on an axis");
	for _ in 0..(f64::from(wall.tiles + 6) / 2.1 * 60.0) as usize {
		session.press(wall.heading.held(), HeldGaitKeys::default());
	}
	let end = session.session_place();
	session.game.finish();
	let lines: Vec<serde_json::Value> = std::fs::read_to_string(&path)
		.expect("the log was written")
		.lines()
		.map(|line| serde_json::from_str(line).expect("every line is JSON"))
		.collect();
	let _ = std::fs::remove_dir_all(&folder);
	assert_eq!(lines[0]["kind"], "header");
	assert_eq!(lines.last().expect("lines")["kind"], "end");
	let updates: Vec<&serde_json::Value> =
		lines.iter().filter(|line| line["kind"] == "update").collect();
	let numbers: Vec<u64> = updates.iter().map(|line| line["n"].as_u64().expect("n")).collect();
	assert!(numbers.windows(2).all(|pair| pair[0] + 1 == pair[1]), "one line for each update");
	let last = updates.last().expect("updates");
	let logged = (last["pos"][0].as_f64().expect("x"), last["pos"][1].as_f64().expect("y"));
	assert!(
		(logged.0 - end.0).abs() < 1e-9 && (logged.1 - end.1).abs() < 1e-9,
		"the last place is the session's: {logged:?} against {end:?}"
	);
	assert_eq!(last["hit"]["by"], "wall", "{last}");
}
