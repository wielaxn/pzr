//! The scene thread: the world, the sprite packs and the building of pictures, off the thread that shows the window.
//!
//! The main thread asks for the picture of a camera ([`SceneThread::request`]) and gets back canvases: world pictures of a
//! rectangle larger than the window, drawn once, from which it shows the window's part for every camera step. This thread
//! asks the renderer's app for each newest camera whether the canvas it holds still has exactly the sprites an exact picture of that
//! camera would have in the window (the Check stage); when it does not, it has the app draw the part that changed again, or a new canvas
//! centred on the camera. The decisions are the app's systems (`canvas_is_exact`, `compare_with_canvas`, `paint_canvas`,
//! `repaint_canvas`); this thread keeps the mailbox, the order of the three questions and the messages. See `docs/performance/client-frame.md`.

use std::path::PathBuf;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Condvar, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use pz_entities::{App, Runner};
use pz_render_shared::character_model::DressedMesh;
use pz_render_shared::ecs::resources::gpu::Show;
use pz_render_shared::ecs::resources::played_body::PlayedBody;
use pz_render_shared::floor_items::FloorItem;
use pz_render_shared::types::canvas::CanvasOutlines;
use pz_render_shared::world::ObjectSwing;
use pz_render_shared::world::ObjectHighlight;
use pz_render_shared::gpu::{CanvasMemory, GpuContext};
use pz_render_shared::lighting::LiveClimate;
use pz_render_shared::lighting::vision_shadow::{VisionShadow, polygon_for_view};
use pz_render_shared::output::Picture;
use pz_render_shared::rules::RenderRules;
use pz_render_shared::stopwatch::{Lap, Stopwatch};
use pz_render_shared::types::body_to_draw::BodyToDraw;
use pz_render_shared::types::canvas::Canvas;
use pz_render_shared::types::vision_casters::VisionCasters;
use pz_render_shared::view::{
	CANVAS_FORMAT, FrameMaker, RenderTarget, RenderView, ViewDescription, WorldPainter,
};
use pz_render_shared::world::SharedTerrain;

use crate::client_world::ClientWorld;
use crate::ecs::resources::late::Late;
use crate::ecs::scene::plugin::ScenePlugin;
use crate::ecs::scene::resources::{
	CheckLaps, SceneFrames, SceneOutbox, SceneRequest, SceneSettings, SceneWorld,
};
use crate::ecs::scene::stages::SceneStage;
use crate::logic::answer_timing::{AnswerTiming, STAGE_NAMES};
use crate::logic::fade_clock::FadeClock;
use crate::logic::renderer_kind::RendererKind;
use crate::renderer_choice::{WarmedScene, choose_painter, choose_view, open_frames};

/// The device the main thread opened, and the painter of a view that draws through one.
type GpuHandover = (GpuContext, Option<Arc<dyn WorldPainter>>, Option<WarmedScene>);

/// What the scene thread tells the main thread.
pub enum SceneMessage {
	/// Steps of loading and how long they took: the world and the sprite packs when they are loaded, and later the release of free memory after the first picture.
	Loaded(Vec<Lap>),
	/// A new canvas, checked against the exact picture of the camera of request `request`.
	Canvas {
		canvas: Canvas,
		request: u64,
		/// The steps of building it, for the timing log.
		steps: Vec<Lap>,
		/// How long the answer took from the start of the request: the check that failed and the canvas.
		answer: Duration,
		/// The steps of the check that failed.
		check_steps: Vec<Lap>,
		/// Where the time of the answer went, from the ask to the sending.
		timing: AnswerTiming,
	},
	/// The canvas still shown is exact for the camera of request `request`.
	Verified {
		request: u64,
		check: Duration,
		/// The steps of the check, for the timing log.
		steps: Vec<Lap>,
		/// Where the time of the answer went, from the ask to the sending.
		timing: AnswerTiming,
	},
	/// What blocks the character's sight around the camera of the request just served: the window casts the vision polygon of each pass from it
	/// (the canvases hold no polygon). `None`: the pictures draw no polygon.
	Casters(Option<Arc<VisionCasters>>),
	/// The fade value of the most faded tree the request just served drew, for the frame trace; `None`: no tree was drawn.
	TreeProbe(Option<f32>),
	/// What the played character's 3D body is made of (its meshes, skeleton and footprint), when it changed; `None`: the pictures draw no 3D body.
	Body(Option<BodyToDraw>),
	/// With `--check-exact`: the picture shown for request `request` was compared with the exact picture of its camera and this many
	/// pixels differed.
	Checked {
		request: u64,
		differing: usize,
	},
	/// The scene thread cannot go on.
	Failed(String),
}

/// What the scene thread needs to start: where the install is and what it draws with.
pub struct SceneStart {
	pub install: PathBuf,
	pub rules: RenderRules,
	/// How often the stock renews the light: the client option `lightFPS`.
	pub light_fps: u32,
	/// How dark the vision polygon is: the client option `viewConeOpacity`.
	pub view_cone_opacity: u32,
	pub renderer: RendererKind,
	/// Compare every answer with the exact picture of its camera (slow; for tests).
	pub check_exact: bool,
	/// Draw every canvas whole (see `Options::whole_canvases`).
	pub whole_canvases: bool,
	/// How the sizes of the atlas and of the canvases are chosen (see `Options::canvas_memory`).
	pub canvas_memory: CanvasMemory,
	/// The game's world, which the simulation holds and this thread only reads and makes chunks of; `None`: the install's default world, built
	/// here for a window that plays no game.
	pub world: Option<SharedTerrain>,
}

/// A request the thread has taken up: the camera, its number, when the main thread asked and when the thread took it.
#[derive(Clone, Copy)]
struct Taken {
	view: ViewDescription,
	number: u64,
	/// The window draws the 3D body itself: the picture leaves it out.
	body_left: bool,
	/// The time of the main thread's pass that asked: the frame the request stands for.
	pass_time: Duration,
	asked: Instant,
	taken: Instant,
}

/// The newest request, which replaces any older one that was not taken yet.
#[derive(Default)]
struct Mailbox {
	newest: Option<Taken>,
	/// How the played character's body stands, as the main thread last said: the pose and the angle the next picture draws it with.
	body: PlayedBody,
	/// The climate the pictures are lit by, as the main thread last said.
	climate: Option<LiveClimate>,
	/// The items lying on the squares of the game, as the main thread last said.
	floor_items: Arc<Vec<FloorItem>>,
	/// The doors of the game that are swinging, as the main thread last said.
	object_swings: Arc<Vec<ObjectSwing>>,
	/// The objects of the game that scripts hold highlighted, as the main thread last said.
	object_highlights: Arc<Vec<ObjectHighlight>>,
	stop: bool,
}

struct Shared {
	mailbox: Mutex<Mailbox>,
	changed: Condvar,
}

/// The scene thread as the main thread holds it.
pub struct SceneThread {
	shared: Arc<Shared>,
	messages: Mutex<Receiver<SceneMessage>>,
	gpu_sender: Option<Sender<GpuHandover>>,
	handle: Option<JoinHandle<()>>,
}

impl SceneThread {
	/// Starts the thread. It loads the world and the sprite packs at once and waits for the GPU (`give_gpu`) before it draws.
	pub fn start(start: SceneStart) -> SceneThread {
		let shared = Arc::new(Shared {
			mailbox: Mutex::new(Mailbox::default()),
			changed: Condvar::new(),
		});
		let (message_sender, messages) = channel();
		let (gpu_sender, gpu_receiver) = channel();
		let thread_shared = shared.clone();
		let handle = std::thread::Builder::new()
			.name("pzr-scene".to_owned())
			.spawn(move || {
				let failure_sender = message_sender.clone();
				if let Err(message) = run(start, thread_shared, message_sender, gpu_receiver) {
					let _ = failure_sender.send(SceneMessage::Failed(message));
				}
			})
			.expect("the operating system starts threads");
		SceneThread {
			shared,
			messages: Mutex::new(messages),
			gpu_sender: Some(gpu_sender),
			handle: Some(handle),
		}
	}

	/// Hands the GPU to the thread once the main thread has opened it.
	pub fn give_gpu(
		&self,
		context: GpuContext,
		painter: Option<Arc<dyn WorldPainter>>,
		warmed: Option<WarmedScene>,
	) {
		if let Some(sender) = &self.gpu_sender {
			let _ = sender.send((context, painter, warmed));
		}
	}

	/// Tells the thread how the played character's body stands; the next picture it serves is drawn with it (a change makes the main thread
	/// ask again: the view description carries the pose's serial).
	pub fn set_played_body(
		&self,
		body: PlayedBody,
	) {
		lock(&self.shared.mailbox).body = body;
	}

	/// Tells the thread the climate of the game: the next picture it serves is lit by it (a change makes the main thread ask again).
	pub fn set_live_climate(
		&self,
		climate: Option<LiveClimate>,
	) {
		lock(&self.shared.mailbox).climate = climate;
	}

	/// Tells the thread the items lying on the squares of the game: the next picture it serves draws them (a change makes the main thread ask again).
	pub fn set_floor_items(
		&self,
		items: Arc<Vec<FloorItem>>,
	) {
		lock(&self.shared.mailbox).floor_items = items;
	}

	/// Tells the thread the doors of the game that are swinging: the next picture it serves draws each from its model at the time of its clip.
	pub fn set_object_swings(
		&self,
		swings: Arc<Vec<ObjectSwing>>,
	) {
		lock(&self.shared.mailbox).object_swings = swings;
	}

	/// Tells the thread the objects of the game that scripts hold highlighted: the next picture it serves draws each tinted with its highlight colour.
	pub fn set_object_highlights(
		&self,
		highlights: Arc<Vec<ObjectHighlight>>,
	) {
		lock(&self.shared.mailbox).object_highlights = highlights;
	}

	/// Asks for the picture of `view`; a request not taken yet is replaced. `number` counts the requests. `body_left` says the window draws the
	/// played character's 3D body itself, so the picture leaves it out. `pass_time` is the time of the pass that asks.
	pub fn request(
		&self,
		view: ViewDescription,
		number: u64,
		body_left: bool,
		pass_time: Duration,
	) {
		let mut mailbox = lock(&self.shared.mailbox);
		let now = Instant::now();
		mailbox.newest = Some(Taken {
			view,
			number,
			body_left,
			pass_time,
			asked: now,
			taken: now,
		});
		self.shared.changed.notify_one();
	}

	/// What the thread has said since the last call.
	pub fn messages(&self) -> Vec<SceneMessage> {
		lock(&self.messages).try_iter().collect()
	}

	/// Waits for a message for at most `timeout`.
	pub fn wait_for_message(
		&self,
		timeout: Duration,
	) -> Option<SceneMessage> {
		lock(&self.messages).recv_timeout(timeout).ok()
	}
}

impl Drop for SceneThread {
	fn drop(&mut self) {
		lock(&self.shared.mailbox).stop = true;
		self.shared.changed.notify_one();
		// A thread still waiting for the GPU stops when it can no longer come.
		self.gpu_sender = None;
		if let Some(handle) = self.handle.take() {
			let _ = handle.join();
		}
	}
}

fn lock<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
	mutex.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// What the thread owns while it runs: the app that answers requests, and what only the check against the exact picture needs.
struct Scene {
	runner: Runner,
	context: GpuContext,
	/// With `--check-exact`: the painter that shows the canvas for the comparison.
	check_painter: Option<Arc<dyn WorldPainter>>,
	rules: RenderRules,
	/// With `--check-exact`: a view that draws exact pictures, the reference.
	reference: Option<Box<dyn RenderView + 'static>>,
	/// The clock of the tree fade (`logic/fade_clock.rs`).
	clock: FadeClock,
	/// How the played character's body stands in the pictures served now.
	body: PlayedBody,
	/// The climate the pictures are lit by now.
	climate: Option<LiveClimate>,
	/// The items lying on the squares of the game now.
	floor_items: Arc<Vec<FloorItem>>,
	/// The doors swinging in the game now.
	object_swings: Arc<Vec<ObjectSwing>>,
	/// The objects of the game highlighted now.
	object_highlights: Arc<Vec<ObjectHighlight>>,
	/// The meshes of the body the main thread was last told of.
	told_body: Option<Arc<[DressedMesh]>>,
}

/// How often the scene is drawn again while a tree is fading or seen squares await their marking, and nothing else asks for a picture (60 a second).
const FADE_REDRAW_EVERY: Duration = Duration::from_micros(16_000);

fn run(
	start: SceneStart,
	shared: Arc<Shared>,
	messages: Sender<SceneMessage>,
	gpu: Receiver<GpuHandover>,
) -> Result<(), String> {
	let (world, mut frames, steps) = load_world_and_packs(&start)?;
	frames.set_rules(start.rules);
	frames.set_light_fps(start.light_fps);
	frames.set_view_cone_opacity(start.view_cone_opacity);
	let _ = messages.send(SceneMessage::Loaded(steps));
	let Ok((context, painter, warmed)) = gpu.recv() else {
		return Ok(());
	};
	tell_when_device_is_lost(&context, messages.clone());
	let budget = start.canvas_memory.budget(&context);
	frames.set_canvas_budget(budget);
	frames.give_gpu(context.clone(), painter);
	if let Some(warmed) = warmed {
		warmed.install(frames.resources());
	}
	let check_painter = if start.check_exact {
		Some(choose_painter(start.renderer, &context).map_err(|e| e.to_string())?)
	} else {
		None
	};
	let reference = if start.check_exact {
		// A test-only option: the context lives as long as the process so the reference view can borrow it.
		let kept: &'static GpuContext = Box::leak(Box::new(context.clone()));
		let mut view =
			choose_view(start.renderer, kept, &start.install).map_err(|e| e.to_string())?;
		view.frame_maker().set_rules(start.rules);
		view.frame_maker().set_light_fps(start.light_fps);
		Some(view)
	} else {
		None
	};
	let mut app = App::new(&SceneStage::ALL);
	app.resources.insert(SceneWorld {
		shared: world.shared(),
		world,
	});
	app.resources.insert(SceneFrames(frames));
	app.resources.insert(SceneSettings {
		whole_canvases: start.whole_canvases,
		budget,
		texture_limit: context.max_texture_side(),
		context: context.clone(),
	});
	app.add_plugin(ScenePlugin);
	let mut scene = Scene {
		runner: app.finish().map_err(|e| format!("{e:?}"))?,
		context,
		check_painter,
		rules: start.rules,
		reference,
		body: PlayedBody::default(),
		climate: None,
		floor_items: Arc::default(),
		object_swings: Arc::default(),
		object_highlights: Arc::default(),
		told_body: None,
		clock: FadeClock::default(),
	};
	let mut latest: Option<Taken> = None;
	let mut fading = false;
	let mut first_picture_served = false;
	loop {
		match next_request(&shared, fading.then_some(FADE_REDRAW_EVERY)) {
			Wake::Stop => break,
			Wake::Request(taken) => latest = Some(taken),
			Wake::Idle => {
				// The same camera again: it is asked for now.
				let now = Instant::now();
				latest = latest.map(|last| Taken {
					asked: now,
					taken: now,
					..last
				});
			}
		}
		// A tree still fading is drawn again with the same camera, so its next step shows.
		if let Some(taken) = latest {
			{
				let mailbox = lock(&shared.mailbox);
				scene.body = mailbox.body.clone();
				scene.climate = mailbox.climate;
				scene.floor_items = mailbox.floor_items.clone();
				scene.object_swings = mailbox.object_swings.clone();
				scene.object_highlights = mailbox.object_highlights.clone();
			}
			fading = scene.serve(taken, &messages)?;
			if !first_picture_served {
				first_picture_served = true;
				release_loading_memory(&messages);
			}
		}
	}
	Ok(())
}

// pzr:dev D415 once the first picture is drawn and its sprites are cut, the allocator's free pages (what the world's loading left) go back to the system; the stock has no counterpart
/// Hands the allocator's free memory back, once, after the first picture: the world's loading and the first frame's work leave
/// about 200 MB the allocator would only return later on its own. The time it took goes to the timing log as a loading step.
fn release_loading_memory(messages: &Sender<SceneMessage>) {
	let started = Instant::now();
	pz_allocator::release_free_memory();
	let lap = Lap {
		name: "release free memory after the first picture",
		duration: started.elapsed(),
	};
	let _ = messages.send(SceneMessage::Loaded(vec![lap]));
}

/// The one canvas failure that ends the client: the device is gone, and nothing can be drawn or shown again.
fn tell_when_device_is_lost(
	context: &GpuContext,
	messages: Sender<SceneMessage>,
) {
	context.device.set_device_lost_callback(move |reason, message| {
		if reason != wgpu::DeviceLostReason::Destroyed {
			let _ =
				messages.send(SceneMessage::Failed(format!("the GPU device was lost: {message}")));
		}
	});
}

/// Opens the world and the sprite packs side by side; the steps say how long each took.
fn load_world_and_packs(start: &SceneStart) -> Result<(ClientWorld, FrameMaker, Vec<Lap>), String> {
	let timed = |name: &'static str, started: Instant| Lap {
		name,
		duration: started.elapsed(),
	};
	std::thread::scope(|scope| {
		let packs = scope.spawn(|| {
			let started = Instant::now();
			let frames = open_frames(start.renderer, &start.install);
			(frames, timed("tile tables and sprite packs", started))
		});
		let started = Instant::now();
		let world = match &start.world {
			Some(world) => Ok(ClientWorld::of_game(world.clone())),
			None => ClientWorld::open(&start.install),
		};
		let world_lap = timed("world", started);
		let (frames, packs_lap) =
			packs.join().map_err(|_| "loading the sprite packs failed".to_owned())?;
		Ok((world?, frames, vec![world_lap, packs_lap]))
	})
}

/// What woke the scene thread.
enum Wake {
	Stop,
	Request(Taken),
	/// The wait ended with no request: a tree is fading or seen squares await their marking, and the last camera is to be drawn again.
	Idle,
}

/// Waits for the newest request; with a `limit` it comes back as [`Wake::Idle`] when none came in that time.
fn next_request(
	shared: &Shared,
	limit: Option<Duration>,
) -> Wake {
	let mut mailbox = lock(&shared.mailbox);
	let until = limit.map(|limit| Instant::now() + limit);
	loop {
		if mailbox.stop {
			return Wake::Stop;
		}
		if let Some(request) = mailbox.newest.take() {
			return Wake::Request(Taken {
				taken: Instant::now(),
				..request
			});
		}
		match until {
			None => {
				mailbox =
					shared.changed.wait(mailbox).unwrap_or_else(|poisoned| poisoned.into_inner());
			}
			Some(until) => {
				let now = Instant::now();
				if now >= until {
					return Wake::Idle;
				}
				mailbox = shared
					.changed
					.wait_timeout(mailbox, until - now)
					.unwrap_or_else(|poisoned| poisoned.into_inner())
					.0;
			}
		}
	}
}

/// Where the time of an answer went: each part has its own clock reading, and the whole runs from the ask to the sending.
fn answer_timing(
	asked: Instant,
	taken: Instant,
	started: Instant,
	ticked: Instant,
	sent: Instant,
	stage_laps: &[Duration],
) -> AnswerTiming {
	let mut stages = [Duration::ZERO; STAGE_NAMES.len()];
	for (slot, lap) in stages.iter_mut().zip(stage_laps) {
		*slot = *lap;
	}
	AnswerTiming {
		mailbox_wait: taken.saturating_duration_since(asked),
		preparing: started.saturating_duration_since(taken),
		stages,
		finishing: sent.saturating_duration_since(ticked),
		total: sent.saturating_duration_since(asked),
	}
}

impl SceneMessage {
	/// Puts where the time of the answer went into the message that answers; the other messages have none.
	fn set_timing(
		&mut self,
		wanted: AnswerTiming,
	) {
		match self {
			SceneMessage::Canvas {
				timing,
				..
			}
			| SceneMessage::Verified {
				timing,
				..
			} => *timing = wanted,
			_ => {}
		}
	}
}

impl Scene {
	/// Answers a request: one tick of the scene app, then the check against the exact picture (a test option) and the messages.
	fn serve(
		&mut self,
		taken: Taken,
		messages: &Sender<SceneMessage>,
	) -> Result<bool, String> {
		let Taken {
			view,
			number: request,
			body_left,
			pass_time,
			asked,
			taken,
		} = taken;
		self.leave_body_to_the_window(body_left);
		let (frame, multiplier) = self.clock.tick(pass_time);
		self.runner
			.resources
			.write::<SceneFrames>()
			.expect("the scene plugin inserts it")
			.0
			.set_tree_clock(frame, multiplier);
		if let Some(reference) = self.reference.as_mut() {
			reference.frame_maker().set_tree_clock(frame, multiplier);
		}
		self.runner
			.resources
			.write::<SceneFrames>()
			.expect("the scene plugin inserts it")
			.0
			.set_played_body(self.body.clone());
		self.runner
			.resources
			.write::<SceneFrames>()
			.expect("the scene plugin inserts it")
			.0
			.set_live_climate(self.climate);
		self.runner
			.resources
			.write::<SceneFrames>()
			.expect("the scene plugin inserts it")
			.0
			.set_floor_items(self.floor_items.clone());
		self.runner
			.resources
			.write::<SceneFrames>()
			.expect("the scene plugin inserts it")
			.0
			.set_object_swings(self.object_swings.clone());
		self.runner
			.resources
			.write::<SceneFrames>()
			.expect("the scene plugin inserts it")
			.0
			.set_object_highlights(self.object_highlights.clone());
		if let Some(reference) = self.reference.as_mut() {
			reference.frame_maker().set_floor_items(self.floor_items.clone());
			reference.frame_maker().set_object_swings(self.object_swings.clone());
			reference.frame_maker().set_object_highlights(self.object_highlights.clone());
			reference.frame_maker().set_live_climate(self.climate);
		}
		let started = Instant::now();
		*self
			.runner
			.resources
			.write::<Late<SceneRequest>>()
			.expect("the scene plugin inserts it") = Late(Some(SceneRequest {
			view,
			number: request,
			started,
		}));
		*self.runner.resources.write::<CheckLaps>().expect("the scene plugin inserts it") =
			CheckLaps(Stopwatch::start());
		let stage_laps = self.runner.tick_timed();
		let mut outbox = std::mem::take(
			&mut *self
				.runner
				.resources
				.write::<SceneOutbox>()
				.expect("the scene plugin inserts it"),
		);
		let ticked = Instant::now();
		self.check_against_exact(&view, request, messages)?;
		self.tell_the_body(&mut outbox);
		self.tell_the_casters(&mut outbox);
		self.tell_the_tree_probe(&mut outbox);
		let sent = Instant::now();
		let timing = answer_timing(asked, taken, started, ticked, sent, &stage_laps);
		for message in &mut outbox.messages {
			message.set_timing(timing);
		}
		for message in outbox.messages {
			let _ = messages.send(message);
		}
		let frames =
			&self.runner.resources.read::<SceneFrames>().expect("the app has the frames").0;
		Ok(frames.trees_are_fading() || frames.seen_squares_await_marking())
	}

	/// Tells the pictures whether the window draws the played character's body itself (to the pictures and to the reference of the check).
	fn leave_body_to_the_window(
		&mut self,
		left: bool,
	) {
		self.runner
			.resources
			.write::<SceneFrames>()
			.expect("the scene plugin inserts it")
			.0
			.leave_body_to_the_host(left);
		if let Some(reference) = self.reference.as_mut() {
			reference.frame_maker().leave_body_to_the_host(left);
		}
	}

	/// Adds a message with what blocks the character's sight around the picture just planned: the window casts the polygon of each pass from it.
	fn tell_the_casters(
		&mut self,
		outbox: &mut SceneOutbox,
	) {
		let casters = self
			.runner
			.resources
			.read::<SceneFrames>()
			.expect("the app has the frames")
			.0
			.vision_casters();
		outbox.messages.push(SceneMessage::Casters(casters));
	}

	/// Adds a message with the fade value of the most faded tree the picture just served drew.
	fn tell_the_tree_probe(
		&mut self,
		outbox: &mut SceneOutbox,
	) {
		let probe = self
			.runner
			.resources
			.read::<SceneFrames>()
			.expect("the app has the frames")
			.0
			.tree_probe();
		outbox.messages.push(SceneMessage::TreeProbe(probe));
	}

	/// Adds a message with the body the pictures drew, when it is not the one the window has (its meshes or its sex changed).
	fn tell_the_body(
		&mut self,
		outbox: &mut SceneOutbox,
	) {
		let template = self
			.runner
			.resources
			.read::<SceneFrames>()
			.expect("the app has the frames")
			.0
			.body_template();
		let kind_of = |body: &Option<BodyToDraw>| body.as_ref().map(|body| body.meshes.clone());
		let same = match (kind_of(&template), &self.told_body) {
			(Some(now), Some(told)) => Arc::ptr_eq(&now, told),
			(None, None) => true,
			_ => false,
		};
		if !same {
			self.told_body = kind_of(&template);
			outbox.messages.push(SceneMessage::Body(template));
		}
	}

	/// With `--check-exact`: compares the picture the window would show from the canvas with the exact picture of the camera.
	fn check_against_exact(
		&mut self,
		view: &ViewDescription,
		request: u64,
		messages: &Sender<SceneMessage>,
	) -> Result<(), String> {
		let held = self
			.runner
			.resources
			.read::<SceneFrames>()
			.expect("the app has the frames")
			.0
			.held_canvas();
		let (Some(reference), Some(held)) = (self.reference.as_mut(), held) else {
			return Ok(());
		};
		let shared_world = self
			.runner
			.resources
			.read::<SceneWorld>()
			.expect("the app has the world")
			.shared
			.clone();
		let (frame, _stats) =
			reference.frame_maker().make(view, &shared_world).map_err(|e| e.to_string())?;
		let mut exact = Picture {
			width: 0,
			height: 0,
			rgba: Vec::new(),
		};
		reference
			.draw_frame(&frame, RenderTarget::Picture(&mut exact))
			.map_err(|e| e.to_string())?;
		let polygon = self
			.runner
			.resources
			.read::<SceneFrames>()
			.expect("the app has the frames")
			.0
			.vision_casters()
			.and_then(|casters| polygon_for_view(view, &casters));
		let shown = self.show_for_check(&held.canvas, view, polygon)?;
		let differing =
			shown.rgba.chunks(4).zip(exact.rgba.chunks(4)).filter(|(a, b)| a != b).count();
		let _ = messages.send(SceneMessage::Checked {
			request,
			differing,
		});
		Ok(())
	}

	/// The window's picture from the canvas, read back.
	fn show_for_check(
		&self,
		canvas: &Canvas,
		view: &ViewDescription,
		polygon: Option<Arc<VisionShadow>>,
	) -> Result<Picture, String> {
		let size = view.target_size;
		let target = self.context.device.create_texture(&wgpu::TextureDescriptor {
			label: Some("picture to check"),
			size: wgpu::Extent3d {
				width: size.0,
				height: size.1,
				depth_or_array_layers: 1,
			},
			mip_level_count: 1,
			sample_count: 1,
			dimension: wgpu::TextureDimension::D2,
			format: CANVAS_FORMAT,
			usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
			view_formats: &[],
		});
		let picture = view.picture_area();
		let painter = self.check_painter.as_deref().expect("the check runs with a painter");
		Show {
			canvas: canvas.texture.clone(),
			depth: canvas.depth.clone(),
			origin: (
				(picture.left - canvas.area.left) as u32,
				(picture.top - canvas.area.top) as u32,
			),
			picture: (picture.width as u32, picture.height as u32),
			window: size,
			phase: (0, 0),
			rules: self.rules,
			target: target.clone(),
			polygon,
			marker: Vec::new(),
			bodies: Vec::new(),
			weather: None,
			season_tint: 0.0,
			outlines: CanvasOutlines::default(),
			zoom: 1.0,
		}
		.draw_with(painter);
		self.context.read_texture_rgba(&target, size).map_err(|e| e.to_string())
	}
}
