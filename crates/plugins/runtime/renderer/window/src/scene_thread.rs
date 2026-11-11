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
use pz_render_shared::ecs::resources::gpu::Show;
use pz_render_shared::ecs::resources::played_body::PlayedBody;
use pz_render_shared::gpu::{CanvasMemory, GpuContext};
use pz_render_shared::output::Picture;
use pz_render_shared::rules::RenderRules;
use pz_render_shared::stopwatch::{Lap, Stopwatch};
use pz_render_shared::types::canvas::Canvas;
use pz_render_shared::view::{
	CANVAS_FORMAT, FrameMaker, RenderTarget, RenderView, ViewDescription, WorldPainter,
};

use crate::client_world::ClientWorld;
use crate::ecs::resources::late::Late;
use crate::ecs::scene::plugin::ScenePlugin;
use crate::ecs::scene::resources::{
	CheckLaps, SceneFrames, SceneOutbox, SceneRequest, SceneSettings, SceneWorld,
};
use crate::ecs::scene::stages::SceneStage;
use crate::logic::renderer_kind::RendererKind;
use crate::renderer_choice::{WarmedScene, choose_painter, choose_view, open_frames};

/// The device the main thread opened, and the painter of a view that draws through one.
type GpuHandover = (GpuContext, Option<Arc<dyn WorldPainter>>, Option<WarmedScene>);

/// What the scene thread tells the main thread.
pub enum SceneMessage {
	/// The world and the sprite packs are loaded; the steps and how long they took.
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
	},
	/// The canvas still shown is exact for the camera of request `request`.
	Verified {
		request: u64,
		check: Duration,
		/// The steps of the check, for the timing log.
		steps: Vec<Lap>,
	},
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
	pub renderer: RendererKind,
	/// Compare every answer with the exact picture of its camera (slow; for tests).
	pub check_exact: bool,
	/// Draw every canvas whole (see `Options::whole_canvases`).
	pub whole_canvases: bool,
	/// How the sizes of the atlas and of the canvases are chosen (see `Options::canvas_memory`).
	pub canvas_memory: CanvasMemory,
}

/// The newest request, which replaces any older one that was not taken yet.
#[derive(Default)]
struct Mailbox {
	newest: Option<(ViewDescription, u64)>,
	/// How the played character's body stands, as the main thread last said: the pose and the angle the next picture draws it with.
	body: PlayedBody,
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

	/// Asks for the picture of `view`; a request not taken yet is replaced. `number` counts the requests.
	pub fn request(
		&self,
		view: ViewDescription,
		number: u64,
	) {
		let mut mailbox = lock(&self.shared.mailbox);
		mailbox.newest = Some((view, number));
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
	/// The clock of the tree fade: the number of the frame being drawn and when the last one was.
	clock: FadeClock,
	/// How the played character's body stands in the pictures served now.
	body: PlayedBody,
}

/// Tree fade (spec tree-fade.md TF8): every served request is one drawn frame, and a tree steps `0.045 x m` in it, `m` being the 30-frame
/// multiplier of the time since the previous drawn frame.
struct FadeClock {
	frame: u64,
	last: Option<Instant>,
}

/// The longest time one drawn frame counts for: after a stall the trees do not jump (the game smooths its frame time).
const LONGEST_FRAME: Duration = Duration::from_millis(100);
/// The 30-frame multiplier of a client frame that lasted `seconds` is 30 times that (the client does not smooth it: `time/frame-time-multiplier.md`
/// M3, which `pz-time` implements as `FrameTimeMultiplier::of_update_lasting`; the window crate may not depend on `pz-time`).
const UPDATES_PER_SECOND_OF_A_MULTIPLIER_OF_ONE: f64 = 30.0;
/// How often the scene is drawn again while a tree is fading and nothing else asks for a picture (60 a second).
const FADE_REDRAW_EVERY: Duration = Duration::from_micros(16_000);

impl FadeClock {
	/// The next frame: its number and multiplier (0.5 for the first, which has no frame before it, as at 60 frames a second).
	fn tick(&mut self) -> (u64, f32) {
		let now = Instant::now();
		let seconds = self
			.last
			.map_or(1.0 / 60.0, |last| now.duration_since(last).min(LONGEST_FRAME).as_secs_f64());
		self.last = Some(now);
		self.frame += 1;
		(self.frame, (UPDATES_PER_SECOND_OF_A_MULTIPLIER_OF_ONE * seconds) as f32)
	}
}

fn run(
	start: SceneStart,
	shared: Arc<Shared>,
	messages: Sender<SceneMessage>,
	gpu: Receiver<GpuHandover>,
) -> Result<(), String> {
	let (world, mut frames, steps) = load_world_and_packs(&start)?;
	frames.set_rules(start.rules);
	frames.set_light_fps(start.light_fps);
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
		clock: FadeClock {
			frame: 0,
			last: None,
		},
	};
	let mut latest: Option<(ViewDescription, u64)> = None;
	let mut fading = false;
	loop {
		match next_request(&shared, fading.then_some(FADE_REDRAW_EVERY)) {
			Wake::Stop => break,
			Wake::Request(view, request) => latest = Some((view, request)),
			Wake::Idle => {}
		}
		// A tree still fading is drawn again with the same camera, so its next step shows.
		if let Some((view, request)) = latest {
			scene.body = lock(&shared.mailbox).body.clone();
			fading = scene.serve(view, request, &messages)?;
		}
	}
	Ok(())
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
		let world = ClientWorld::open(&start.install);
		let world_lap = timed("world", started);
		let (frames, packs_lap) =
			packs.join().map_err(|_| "loading the sprite packs failed".to_owned())?;
		Ok((world?, frames, vec![world_lap, packs_lap]))
	})
}

/// What woke the scene thread.
enum Wake {
	Stop,
	Request(ViewDescription, u64),
	/// The wait ended with no request: a tree is fading and the last camera is to be drawn again.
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
		if let Some((view, request)) = mailbox.newest.take() {
			return Wake::Request(view, request);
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

impl Scene {
	/// Answers a request: one tick of the scene app, then the check against the exact picture (a test option) and the messages.
	fn serve(
		&mut self,
		view: ViewDescription,
		request: u64,
		messages: &Sender<SceneMessage>,
	) -> Result<bool, String> {
		let (frame, multiplier) = self.clock.tick();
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
		*self
			.runner
			.resources
			.write::<Late<SceneRequest>>()
			.expect("the scene plugin inserts it") = Late(Some(SceneRequest {
			view,
			number: request,
			started: Instant::now(),
		}));
		*self.runner.resources.write::<CheckLaps>().expect("the scene plugin inserts it") =
			CheckLaps(Stopwatch::start());
		self.runner.tick();
		let outbox = std::mem::take(
			&mut *self
				.runner
				.resources
				.write::<SceneOutbox>()
				.expect("the scene plugin inserts it"),
		);
		self.check_against_exact(&view, request, messages)?;
		for message in outbox.messages {
			let _ = messages.send(message);
		}
		let fading = self
			.runner
			.resources
			.read::<SceneFrames>()
			.expect("the app has the frames")
			.0
			.trees_are_fading();
		Ok(fading)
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
		let shown = self.show_for_check(&held.canvas, view)?;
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
			origin: (
				(picture.left - canvas.area.left) as u32,
				(picture.top - canvas.area.top) as u32,
			),
			picture: (picture.width as u32, picture.height as u32),
			window: size,
			rules: self.rules,
			target: target.clone(),
			marker: Vec::new(),
		}
		.draw_with(painter);
		self.context.read_texture_rgba(&target, size).map_err(|e| e.to_string())
	}
}
