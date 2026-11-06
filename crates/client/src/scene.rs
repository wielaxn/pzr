//! The scene thread: the world, the sprite packs and the building of pictures, off the thread that shows the window.
//!
//! The main thread asks for the picture of a camera ([`SceneThread::request`]) and gets back canvases: world pictures of a
//! rectangle larger than the window, drawn once, from which it shows the window's part for every camera step. This thread
//! keeps one canvas and, for each newest camera, checks that the canvas still holds exactly the sprites an exact picture of that
//! camera would hold in the window ([`PictureMap::same_in_window`]); when it does not, it draws a new canvas centred on the
//! camera. See `docs/performance/client-frame.md`.

use std::path::PathBuf;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Condvar, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use pz_render_shared::frame::{CanvasBudget, CanvasChange, PictureMap, WorldRect};
use pz_render_shared::gpu::GpuContext;
use pz_render_shared::output::Picture;
use pz_render_shared::rules::RenderRules;
use pz_render_shared::stopwatch::{Lap, Stopwatch};
use pz_render_shared::view::{
	CANVAS_FORMAT, FrameMaker, PixelRegion, RenderTarget, RenderView, ViewDescription,
	WorldPainter, canvas_description,
};

use crate::views::{RendererKind, choose_view};
use crate::world::ClientWorld;

/// A canvas is drawn again whole when the part that changed is more than this share of it (two fifths): then the whole costs little more.
const REDRAW_AT_MOST_PERCENT: i64 = 40;

/// A world picture of a rectangle of the world, drawn and ready to be shown from.
#[derive(Clone)]
pub struct Canvas {
	/// Counts the canvases drawn, so the main thread can tell a new one from the one it shows.
	pub number: u64,
	pub texture: wgpu::Texture,
	/// Where the canvas lies in the world (zoom-1 pixels).
	pub area: WorldRect,
	/// Drawn whole, not made from the held canvas by drawing again the part that changed.
	pub whole: bool,
}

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
	Checked { request: u64, differing: usize },
	/// The scene thread cannot go on.
	Failed(String),
}

/// What the scene thread needs to start: where the install is and what it draws with.
pub struct SceneStart {
	pub install: PathBuf,
	pub rules: RenderRules,
	pub renderer: RendererKind,
	/// Compare every answer with the exact picture of its camera (slow; for tests).
	pub check_exact: bool,
	/// Draw every canvas whole (see `Options::whole_canvases`).
	pub whole_canvases: bool,
	/// How the sizes of the atlas and of the canvases are chosen (see `Options::canvas_memory`).
	pub canvas_memory: CanvasMemory,
}

/// How the sizes of the persistent atlas and of the canvases are chosen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CanvasMemory {
	/// From the GPU's texture limit and the video memory free at start (`CanvasBudget::choose`).
	#[default]
	Auto,
	/// The 8192 squared atlas and half a window of margin, whatever the memory.
	Full,
	/// The 4096 squared atlas and a quarter window of margin.
	Reduced,
}

impl CanvasMemory {
	pub fn parse(text: &str) -> Result<CanvasMemory, String> {
		match text {
			"auto" => Ok(CanvasMemory::Auto),
			"full" => Ok(CanvasMemory::Full),
			"reduced" => Ok(CanvasMemory::Reduced),
			other => Err(format!(
				"--canvas-memory is auto, full or reduced, not {other:?}"
			)),
		}
	}

	/// The budget on this GPU, limited by what its textures allow.
	pub fn budget(self, context: &GpuContext) -> CanvasBudget {
		match self {
			CanvasMemory::Auto => context.canvas_budget(),
			CanvasMemory::Full => CanvasBudget::FULL.limited_to(context.max_texture_side()),
			CanvasMemory::Reduced => CanvasBudget::REDUCED.limited_to(context.max_texture_side()),
		}
	}
}

/// The newest request, which replaces any older one that was not taken yet.
#[derive(Default)]
struct Mailbox {
	newest: Option<(ViewDescription, u64)>,
	stop: bool,
}

struct Shared {
	mailbox: Mutex<Mailbox>,
	changed: Condvar,
}

/// The scene thread as the main thread holds it.
pub struct SceneThread {
	shared: Arc<Shared>,
	messages: Receiver<SceneMessage>,
	gpu_sender: Option<Sender<(GpuContext, Arc<dyn WorldPainter>)>>,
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
			messages,
			gpu_sender: Some(gpu_sender),
			handle: Some(handle),
		}
	}

	/// Hands the GPU to the thread once the main thread has opened it.
	pub fn give_gpu(&self, context: GpuContext, painter: Arc<dyn WorldPainter>) {
		if let Some(sender) = &self.gpu_sender {
			let _ = sender.send((context, painter));
		}
	}

	/// Asks for the picture of `view`; a request not taken yet is replaced. `number` counts the requests.
	pub fn request(&self, view: ViewDescription, number: u64) {
		let mut mailbox = lock(&self.shared.mailbox);
		mailbox.newest = Some((view, number));
		self.shared.changed.notify_one();
	}

	/// What the thread has said since the last call.
	pub fn messages(&self) -> impl Iterator<Item = SceneMessage> + '_ {
		self.messages.try_iter()
	}

	/// Waits for a message for at most `timeout`.
	pub fn wait_for_message(&self, timeout: Duration) -> Option<SceneMessage> {
		self.messages.recv_timeout(timeout).ok()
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
	mutex
		.lock()
		.unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// What the thread owns while it runs.
struct Scene {
	world: ClientWorld,
	frames: FrameMaker,
	context: GpuContext,
	painter: Arc<dyn WorldPainter>,
	canvas: Option<(Canvas, PictureMap)>,
	canvases_drawn: u64,
	/// Never draw again the changed part of the held canvas.
	whole_canvases: bool,
	budget: CanvasBudget,
	/// With `--check-exact`: a view that draws exact pictures, the reference.
	reference: Option<Box<dyn RenderView + 'static>>,
}

fn run(
	start: SceneStart,
	shared: Arc<Shared>,
	messages: Sender<SceneMessage>,
	gpu: Receiver<(GpuContext, Arc<dyn WorldPainter>)>,
) -> Result<(), String> {
	let (world, mut frames, steps) = load_world_and_packs(&start)?;
	frames.rules = start.rules;
	let _ = messages.send(SceneMessage::Loaded(steps));
	let Ok((context, painter)) = gpu.recv() else {
		return Ok(());
	};
	let budget = start.canvas_memory.budget(&context);
	frames.set_canvas_budget(budget);
	let reference = if start.check_exact {
		// A test-only option: the context lives as long as the process so the reference view can borrow it.
		let kept: &'static GpuContext = Box::leak(Box::new(context.clone()));
		let mut view =
			choose_view(start.renderer, kept, &start.install).map_err(|e| e.to_string())?;
		view.frame_maker().rules = start.rules;
		Some(view)
	} else {
		None
	};
	let mut scene = Scene {
		world,
		frames,
		context,
		painter,
		canvas: None,
		canvases_drawn: 0,
		whole_canvases: start.whole_canvases,
		budget,
		reference,
	};
	while let Some((view, request)) = next_request(&shared) {
		scene.serve(&view, request, &messages)?;
	}
	Ok(())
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
			let frames = FrameMaker::open(&start.install);
			(frames, timed("tile tables and sprite packs", started))
		});
		let started = Instant::now();
		let world = ClientWorld::open(&start.install);
		let world_lap = timed("world", started);
		let (frames, packs_lap) = packs
			.join()
			.map_err(|_| "loading the sprite packs failed".to_owned())?;
		Ok((world?, frames, vec![world_lap, packs_lap]))
	})
}

/// Waits for the newest request; `None` when the thread is to stop.
fn next_request(shared: &Shared) -> Option<(ViewDescription, u64)> {
	let mut mailbox = lock(&shared.mailbox);
	loop {
		if mailbox.stop {
			return None;
		}
		if let Some(request) = mailbox.newest.take() {
			return Some(request);
		}
		mailbox = shared
			.changed
			.wait(mailbox)
			.unwrap_or_else(|poisoned| poisoned.into_inner());
	}
}

impl Scene {
	/// Answers a request: confirms the canvas, or draws a new one.
	fn serve(
		&mut self,
		view: &ViewDescription,
		request: u64,
		messages: &Sender<SceneMessage>,
	) -> Result<(), String> {
		let window = view.picture_area();
		let started = Instant::now();
		let mut watch = Stopwatch::start();
		self.load_chunks(view, window);
		watch.lap("load chunks");
		let exact = self.frames.map_of(view, self.world.view());
		watch.absorb(exact.phases.clone());
		let holds = self.canvas_is_exact(&window, &exact);
		watch.lap("compare");
		if holds {
			let check = started.elapsed();
			self.check_against_exact(view, request, messages)?;
			let _ = messages.send(SceneMessage::Verified {
				request,
				check,
				steps: watch.into_laps(),
			});
			return Ok(());
		}
		let check_steps = watch.into_laps();
		let (canvas, steps) = match self.redraw_canvas(view, &window, &exact)? {
			Some(redrawn) => redrawn,
			None => self.draw_canvas(view, &window, &exact)?,
		};
		let answer = started.elapsed();
		self.check_against_exact(view, request, messages)?;
		let _ = messages.send(SceneMessage::Canvas {
			canvas,
			request,
			steps,
			answer,
			check_steps,
		});
		Ok(())
	}

	/// With `--check-exact`: compares the picture the window would show from the canvas with the exact picture of the camera.
	fn check_against_exact(
		&mut self,
		view: &ViewDescription,
		request: u64,
		messages: &Sender<SceneMessage>,
	) -> Result<(), String> {
		let (Some(reference), Some((canvas, _))) = (self.reference.as_mut(), self.canvas.as_ref())
		else {
			return Ok(());
		};
		let (frame, _stats) = reference
			.frame_maker()
			.make(view, self.world.view())
			.map_err(|e| e.to_string())?;
		let mut exact = Picture {
			width: 0,
			height: 0,
			rgba: Vec::new(),
		};
		reference
			.draw_frame(&frame, RenderTarget::Picture(&mut exact))
			.map_err(|e| e.to_string())?;
		let shown = self.show_for_check(canvas, view)?;
		let differing = shown
			.rgba
			.chunks(4)
			.zip(exact.rgba.chunks(4))
			.filter(|(a, b)| a != b)
			.count();
		let _ = messages.send(SceneMessage::Checked { request, differing });
		Ok(())
	}

	/// The window's picture from the canvas, read back.
	fn show_for_check(&self, canvas: &Canvas, view: &ViewDescription) -> Result<Picture, String> {
		let size = view.target_size;
		let target = self
			.context
			.device
			.create_texture(&wgpu::TextureDescriptor {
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
		self.painter.show(
			&canvas.texture,
			(
				(picture.left - canvas.area.left) as u32,
				(picture.top - canvas.area.top) as u32,
			),
			(picture.width as u32, picture.height as u32),
			size,
			&self.frames.rules,
			&target,
		);
		self.context
			.read_texture_rgba(&target, size)
			.map_err(|e| e.to_string())
	}

	fn canvas_is_exact(&self, window: &WorldRect, exact: &PictureMap) -> bool {
		self.canvas.as_ref().is_some_and(|(canvas, map)| {
			canvas.area.contains(window) && map.same_in_window(exact, window, &self.frames.rules)
		})
	}

	fn load_chunks(&mut self, view: &ViewDescription, area: WorldRect) {
		for chunk in view.areas_needed_for(area) {
			self.world.ensure_area(chunk);
		}
	}

	/// Makes the canvas it holds the picture of the newest camera by drawing again the part that changed (the cut of a wall, the fade of a
	/// window), in a copy of the canvas. `None` when that is not possible or does not give the exact picture of the window: the caller then
	/// draws a canvas whole.
	fn redraw_canvas(
		&mut self,
		view: &ViewDescription,
		window: &WorldRect,
		exact: &PictureMap,
	) -> Result<Option<(Canvas, Vec<Lap>)>, String> {
		let Some((held, held_map)) = self.canvas.as_ref().filter(|_| !self.whole_canvases) else {
			return Ok(None);
		};
		if !held.area.contains(window) {
			return Ok(None);
		}
		let (held, held_map) = (held.clone(), held_map.clone());
		let mut watch = Stopwatch::start();
		self.load_chunks(view, held.area);
		watch.lap("load chunks");
		let change = match self
			.frames
			.change_canvas(view, held.area, self.world.view(), &held_map)
		{
			Ok(CanvasChange::Redraw(redraw)) => redraw,
			Ok(CanvasChange::Unchanged(_) | CanvasChange::DrawWhole) => return Ok(None),
			Err(_) => {
				self.frames.restart_atlas();
				return Ok(None);
			}
		};
		watch.absorb(change.stats.phases.clone());
		let Some(region) = region_in_canvas(&change.region, &held.area) else {
			self.frames.restart_atlas();
			return Ok(None);
		};
		let texture = self.context.device.create_texture(&canvas_description((
			held.area.width as u32,
			held.area.height as u32,
		)));
		if self
			.painter
			.repaint(&change.frame, &held.texture, &texture, region)
			.is_err()
		{
			self.frames.restart_atlas();
			return Ok(None);
		}
		watch.lap("redraw and submit");
		if !change.map.same_in_window(exact, window, &self.frames.rules) {
			return Ok(None);
		}
		self.canvases_drawn += 1;
		let canvas = Canvas {
			number: self.canvases_drawn,
			texture,
			area: held.area,
			whole: false,
		};
		self.canvas = Some((canvas.clone(), change.map));
		Ok(Some((canvas, watch.into_laps())))
	}

	/// Draws a canvas around the window, or exactly the window when the larger plan does not agree with the exact picture there.
	fn draw_canvas(
		&mut self,
		view: &ViewDescription,
		window: &WorldRect,
		exact: &PictureMap,
	) -> Result<(Canvas, Vec<Lap>), String> {
		let larger = canvas_area(window, &self.budget);
		let attempts = if larger == *window {
			vec![*window]
		} else {
			vec![larger, *window]
		};
		for area in attempts {
			let mut watch = Stopwatch::start();
			self.load_chunks(view, area);
			watch.lap("load chunks");
			let mapped = self
				.frames
				.make_canvas(view, area, self.world.view(), Some(exact.references))
				.map_err(|e| e.to_string())?;
			watch.absorb(mapped.stats.phases.clone());
			if area != *window && !mapped.map.same_in_window(exact, window, &self.frames.rules) {
				self.frames.restart_atlas();
				continue;
			}
			let texture = self
				.context
				.device
				.create_texture(&canvas_description((area.width as u32, area.height as u32)));
			self.painter
				.paint(&mapped.frame, &texture)
				.map_err(|e| e.to_string())?;
			watch.lap("record and submit");
			self.canvases_drawn += 1;
			let canvas = Canvas {
				number: self.canvases_drawn,
				texture,
				area,
				whole: true,
			};
			self.canvas = Some((canvas.clone(), mapped.map));
			return Ok((canvas, watch.into_laps()));
		}
		Err("no canvas could be drawn".to_owned())
	}
}

/// The region of the world as pixels of a canvas that lies at `area`, or `None` when it is larger than the share worth redrawing.
fn region_in_canvas(region: &WorldRect, area: &WorldRect) -> Option<PixelRegion> {
	let left = (region.left - area.left).max(0);
	let top = (region.top - area.top).max(0);
	let right = (region.right() - area.left).min(area.width);
	let bottom = (region.bottom() - area.top).min(area.height);
	if right <= left || bottom <= top {
		return None;
	}
	let share = (right - left) * (bottom - top) * 100 / (area.width * area.height);
	(share <= REDRAW_AT_MOST_PERCENT).then_some(PixelRegion {
		x: left as u32,
		y: top as u32,
		width: (right - left) as u32,
		height: (bottom - top) as u32,
	})
}

/// The world rectangle of the canvas for a window picture: the window's with a margin of half of it on every side (a quarter on a reduced
/// budget), as far as the largest canvas side allows.
pub fn canvas_area(window: &WorldRect, budget: &CanvasBudget) -> WorldRect {
	let margin_x = margin_for(window.width, budget);
	let margin_y = margin_for(window.height, budget);
	WorldRect {
		left: window.left - margin_x,
		top: window.top - margin_y,
		width: window.width + 2 * margin_x,
		height: window.height + 2 * margin_y,
	}
}

fn margin_for(side: i64, budget: &CanvasBudget) -> i64 {
	((i64::from(budget.max_canvas_side) - side) / 2).clamp(0, side / budget.margin_divisor)
}

#[cfg(test)]
mod tests {
	use super::*;

	fn rect(width: i64, height: i64) -> WorldRect {
		WorldRect {
			left: 1000,
			top: 2000,
			width,
			height,
		}
	}

	#[test]
	fn the_canvas_has_half_a_window_of_margin_on_every_side() {
		let canvas = canvas_area(&rect(1920, 1080), &CanvasBudget::FULL);
		assert_eq!(
			canvas,
			WorldRect {
				left: 40,
				top: 1460,
				width: 3840,
				height: 2160
			}
		);
		assert!(canvas.contains(&rect(1920, 1080)));
	}

	fn area_at_origin() -> WorldRect {
		WorldRect {
			left: 1000,
			top: 2000,
			width: 3840,
			height: 2160,
		}
	}

	#[test]
	fn a_small_changed_region_is_a_part_of_the_canvas_in_its_own_pixels() {
		let region = WorldRect {
			left: 1100,
			top: 2050,
			width: 66,
			height: 226,
		};
		let part = region_in_canvas(&region, &area_at_origin()).expect("a small part");
		assert_eq!(
			part,
			PixelRegion {
				x: 100,
				y: 50,
				width: 66,
				height: 226
			}
		);
	}

	#[test]
	fn a_region_that_is_most_of_the_canvas_is_not_worth_redrawing_and_one_outside_it_is_nothing() {
		let area = area_at_origin();
		assert!(region_in_canvas(&area, &area).is_none());
		let outside = WorldRect {
			left: 0,
			top: 0,
			width: 10,
			height: 10,
		};
		assert!(region_in_canvas(&outside, &area).is_none());
		let edge = WorldRect {
			left: 4800,
			top: 4100,
			width: 100,
			height: 100,
		};
		let part = region_in_canvas(&edge, &area).expect("the part inside");
		assert_eq!((part.x + part.width, part.y + part.height), (3840, 2160));
	}

	#[test]
	fn a_large_window_gets_less_margin_and_the_canvas_stays_within_the_gpu_limit() {
		let side = i64::from(CanvasBudget::FULL.max_canvas_side);
		let canvas = canvas_area(&rect(6000, 3000), &CanvasBudget::FULL);
		assert!(canvas.width <= side && canvas.height <= side);
		assert!(canvas.contains(&rect(6000, 3000)));
		assert_eq!(
			canvas_area(&rect(9000, 4000), &CanvasBudget::FULL).width,
			9000
		);
	}

	#[test]
	fn a_reduced_budget_gives_a_quarter_window_of_margin_within_the_smaller_side() {
		let canvas = canvas_area(&rect(1920, 1080), &CanvasBudget::REDUCED);
		assert_eq!(
			canvas,
			WorldRect {
				left: 520,
				top: 1730,
				width: 2880,
				height: 1620
			}
		);
		let large = canvas_area(&rect(3840, 2160), &CanvasBudget::REDUCED);
		assert!(large.contains(&rect(3840, 2160)));
		assert!(large.width <= 4096 && large.height <= 4096);
	}

	#[test]
	fn the_budget_of_a_fake_small_gpu_limit_is_the_reduced_one_and_the_canvas_fits_it() {
		let budget = CanvasBudget::choose(4096, Some(16 * 1024 * 1024 * 1024));
		assert_eq!(budget, CanvasBudget::REDUCED);
		let canvas = canvas_area(&rect(1920, 1080), &budget);
		assert!(canvas.width <= i64::from(budget.max_canvas_side));
	}
}
