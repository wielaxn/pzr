//! What the main thread knows of the scene thread: the cameras asked for, the newest canvas that is exact, and what the window shows.

use std::collections::HashMap;

use pz_render_shared::ecs::resources::gpu::Show;
use pz_render_shared::projection::FollowedPosition;
use pz_render_shared::rules::RenderRules;
use pz_render_shared::types::canvas::Canvas;
use pz_render_shared::view::{ViewDescription, ViewStart};

use crate::display::Display;
use crate::logic::summary::RunSummary;
use crate::logic::timing::TimingLog;
use crate::scene_thread::{SceneMessage, SceneThread};

/// What the picture on the screen was made from, so a step that changes none of it shows nothing new.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ComposedFrom {
	request: u64,
	canvas: u64,
	window: (u32, u32),
}

/// What the loop knows of the scene thread.
#[derive(Default)]
pub struct SceneState {
	/// The newest canvas the scene thread has drawn.
	canvas: Option<Canvas>,
	/// The cameras asked for that no picture was shown for yet, by request number.
	views: HashMap<u64, ViewDescription>,
	/// Requests made so far.
	requested: u64,
	/// The newest request the scene thread has answered, and the canvas that is exact for its camera: the only picture the window
	/// ever shows.
	exact: Option<(u64, Canvas)>,
	last_request: Option<ViewDescription>,
	canvases_drawn: u64,
	whole_canvases_drawn: u64,
	frames_checked: u64,
	frames_inexact: u64,
}

impl SceneState {
	/// Asks the scene thread to draw `description` unless it is the camera asked for last.
	pub fn request_if_changed(
		&mut self,
		scene: &SceneThread,
		description: ViewDescription,
	) {
		if self.last_request.as_ref() == Some(&description) {
			return;
		}
		self.requested += 1;
		self.views.insert(self.requested, description);
		scene.request(description, self.requested);
		self.last_request = Some(description);
	}

	/// Copies what the scene thread drew and checked into the run's report.
	pub fn record_into(
		&self,
		summary: &mut RunSummary,
	) {
		summary.canvases_drawn = self.canvases_drawn;
		summary.whole_canvases_drawn = self.whole_canvases_drawn;
		summary.frames_checked = self.frames_checked;
		summary.frames_inexact = self.frames_inexact;
	}

	/// Whether the newest camera has been answered: the picture shown is the exact one of the camera the window is at.
	pub fn is_settled(&self) -> bool {
		self.exact.as_ref().is_some_and(|(request, _)| *request >= self.requested)
	}
}

/// What the scene thread must draw for the camera.
pub fn describe(
	camera: FollowedPosition,
	zoom: f64,
	start: &ViewStart,
	window: (u32, u32),
) -> ViewDescription {
	ViewDescription {
		player: 0,
		camera,
		facing: start.facing,
		zoom,
		target_size: window,
		lighting: start.lighting,
	}
}

/// Takes what the scene thread has said: new canvases and confirmations.
pub fn apply_scene_messages(
	scene: &SceneThread,
	state: &mut SceneState,
	mut timing: Option<&mut TimingLog>,
) -> Result<(), String> {
	for message in scene.messages() {
		match message {
			SceneMessage::Loaded(steps) => {
				if let Some(log) = timing.as_mut() {
					log.scene_loaded(steps);
				}
			}
			SceneMessage::Canvas {
				canvas,
				request,
				steps,
				answer,
				check_steps,
			} => {
				state.canvases_drawn += 1;
				state.whole_canvases_drawn += u64::from(canvas.whole);
				state.exact = Some((request, canvas.clone()));
				state.canvas = Some(canvas);
				if let Some(log) = timing.as_mut() {
					log.canvas_built(steps, answer, check_steps);
				}
			}
			SceneMessage::Verified {
				request,
				check,
				steps,
			} => {
				if let Some(canvas) = state.canvas.clone() {
					state.exact = Some((request, canvas));
				}
				if let Some(log) = timing.as_mut() {
					log.canvas_checked(check, steps);
				}
			}
			SceneMessage::Checked {
				differing,
				..
			} => {
				state.frames_checked += 1;
				state.frames_inexact += u64::from(differing > 0);
			}
			SceneMessage::Failed(message) => return Err(message),
		}
	}
	Ok(())
}

/// The part of the canvas that is exact for the newest answered camera, to be put through the final pass into the picture texture, unless
/// that is what is shown already. Only exact pictures are ever composed.
pub fn picture_to_show(
	state: &mut SceneState,
	rules: &RenderRules,
	display: &mut Display,
	composed: &mut Option<ComposedFrom>,
) -> Option<Show> {
	let (request, canvas) = state.exact.as_ref()?;
	let description = state.views.get(request)?;
	let window = display.size();
	let picture = description.picture_area();
	if description.target_size != window || !canvas.area.contains(&picture) {
		return None;
	}
	let from = ComposedFrom {
		request: *request,
		canvas: canvas.number,
		window,
	};
	if *composed == Some(from) {
		return None;
	}
	let show = Show {
		canvas: canvas.texture.clone(),
		origin: ((picture.left - canvas.area.left) as u32, (picture.top - canvas.area.top) as u32),
		picture: (picture.width as u32, picture.height as u32),
		window,
		rules: *rules,
		target: display.picture_target().clone(),
	};
	*composed = Some(from);
	let shown = *request;
	state.views.retain(|number, _| *number >= shown);
	Some(show)
}
