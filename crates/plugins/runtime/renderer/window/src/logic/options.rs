//! The options of a window run: plain data. The program reads its command line (the client app, with `clap`) and fills this in.

use std::path::PathBuf;

use pz_audio::UserVolumes;
use pz_camera::ecs::resources::options::CameraOptions;
use pz_options::{AimMarkerOptions, LightingOptions, StockKeyBindings};

use pz_core::local_config::repo_root;

use pz_render_shared::gpu::CanvasMemory;

use crate::logic::renderer_kind::RendererKind;

const SCENES_FOLDER: &str = "tools/oracle/screen_scenes";
/// The scene shown when none is named: the camera scene of the default start (the golden seed's spawn area), its
/// first shot.
pub const DEFAULT_SCENE: &str = "r_cam";
pub const DEFAULT_SIZE: (u32, u32) = (1280, 720);

/// Which GPU to draw on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AdapterChoice {
	/// The best hardware GPU that can draw to the window, else a software one.
	Automatic,
	/// Only a software implementation.
	SoftwareOnly,
	/// The GPU whose name contains this text (any case). The test harness pins its GPU this way.
	Named(String),
}

/// What the command line asked for.
#[derive(Debug, Clone)]
pub struct Options {
	pub scene: PathBuf,
	/// The shot of the scene to start from, by name; the first one when not given.
	pub shot: Option<String>,
	pub install: PathBuf,
	pub size: (u32, u32),
	pub adapter: AdapterChoice,
	/// Which view draws (`--renderer`).
	pub renderer: RendererKind,
	pub resizable: bool,
	/// Present without waiting for the display's refresh (the frame rate is then held only by `fps_limit` and a short floor).
	pub no_vsync: bool,
	/// The most passes of the loop a second (`--fps-limit`); 0 for none: the display decides with vertical sync, and without it the
	/// loop runs as fast as the scene thread's pictures allow.
	pub fps_limit: u32,
	/// Stop after this many presented frames (the smoke test); 0 runs until the window is closed.
	pub frames: u64,
	/// Where to write the presented picture of the last frame as a PNG: the frame the run stops on, or the last one
	/// before the window is closed.
	pub capture: Option<PathBuf>,
	/// Where to write a small JSON report of the run (with the hash of the captured picture).
	pub report: Option<PathBuf>,
	/// How fast a held key pans the free viewer camera, in screen pixels a second.
	pub pan_speed: f64,
	/// The stock camera's options: the zoom list and switch, the automatic zoom, the aim pan.
	pub camera: CameraOptions,
	/// Compare every picture the scene thread answers with the exact picture of its camera and count the differences (slow; for tests).
	pub check_exact: bool,
	/// Draw every canvas whole instead of drawing again the part of the held one that changed (slower; for measuring that gain).
	pub whole_canvases: bool,
	/// The sizes of the atlas and of the canvases: from the GPU and its free memory (`auto`), or fixed.
	pub canvas_memory: CanvasMemory,
	/// Where to write the timing log (`pzr-profile/1` lines) when the run ends.
	pub timing: Option<PathBuf>,
	/// Let an idle window rest: when the camera, the canvas and the window size are unchanged the loop sleeps in the event wait and
	/// presents nothing (`--idle-rest`). Off by default, so the window presents on every pass, paced by the display.
	pub idle_rest: bool,
	/// Where to write the frame trace (`pzr-frame-trace/1` lines: frame time, camera places) when the run ends.
	pub frame_trace: Option<PathBuf>,
	/// The settings file (`pzr-settings.toml`); none reads no file.
	pub settings_file: Option<PathBuf>,
	/// `key=value` settings from the command line (`--set audio.mode=nosound`), in the order given.
	pub settings: Vec<String>,
	/// The stock's key bindings file as read (`Lua/keysB42.ini` of the cache folder); none without a file. The stock's actions take their
	/// keys from here, the `key.NAME=KEY` pairs of `settings` over it.
	pub stock_keys: StockKeyBindings,
	/// The sound volumes of the stock's client options, as the mix's handles.
	pub user_volumes: UserVolumes,
	/// The stock's options of the aim marker (the ring and the firearm reticle) and the pointer hidden while aiming.
	pub aim_marker: AimMarkerOptions,
	/// The stock's options of the light: how often it is renewed.
	pub lighting: LightingOptions,
}

impl Options {
	/// Whether the window shows a picture on every pass of the loop, drawn or not: the default, and always when frames are counted
	/// (the smoke test). Only `--idle-rest` lets an idle window rest until something happens.
	pub fn shows_every_pass(&self) -> bool {
		!self.idle_rest || self.counts_frames()
	}

	/// Whether the run stops after a number of presented frames (the smoke test), so it must end on an exact picture.
	pub fn counts_frames(&self) -> bool {
		self.frames > 0
	}

	/// Whether the last frame has to be read back (a capture file or a report with its hash was asked for).
	pub fn capture_or_report(&self) -> bool {
		self.capture.is_some() || self.report.is_some()
	}
}

/// A bare name is a file of the committed scene folder; anything with a `/` or a `.json` ending is a path.
pub fn scene_path(value: &str) -> PathBuf {
	if value.contains('/') || value.ends_with(".json") {
		return PathBuf::from(value);
	}
	repo_root().join(SCENES_FOLDER).join(format!("{value}.json"))
}
