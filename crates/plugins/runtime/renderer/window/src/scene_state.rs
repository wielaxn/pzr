//! What the main thread knows of the scene thread: the cameras asked for, the newest canvas that is exact, and what the window shows.

use std::collections::HashMap;

use pz_render_shared::aim_marker::MarkerDraw;
use pz_render_shared::ecs::resources::gpu::Show;
use pz_render_shared::projection::FollowedPosition;
use pz_render_shared::rules::RenderRules;
use pz_render_shared::types::canvas::Canvas;
use pz_render_shared::view::{ViewDescription, ViewStart};

use crate::display::Display;
use crate::logic::eight_way_facing::eight_way_facing;
use crate::logic::summary::RunSummary;
use crate::logic::texture_fit::fit_view_to_limit;
use crate::logic::timing::TimingLog;
use crate::logic::zoom_rules::rules_for_zoom;
use crate::scene_thread::{SceneMessage, SceneThread};

/// What the picture on the screen was made from, so a step that changes none of it shows nothing new. The aim marker is part of it: a
/// pointer that moved, or an aim that began or ended, makes a new picture.
#[derive(Debug, Clone, PartialEq)]
pub struct ComposedFrom {
	request: u64,
	canvas: u64,
	window: (u32, u32),
	marker: Vec<MarkerDraw>,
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
	/// The zoom the last cap to the texture limit asked for, so each new cap is told once.
	capped_zoom: Option<f64>,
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
		// A change of the body's pose alone is asked again under the same number: the picture shown stays exact for the camera, and the new pose
		// shows when the scene thread has drawn it (an animated body changes every update, and a thread that is slower than that would never
		// answer the newest request).
		let pose_only = self.last_request.is_some_and(|last| {
			last == ViewDescription {
				pose_serial: last.pose_serial,
				..description
			}
		});
		if pose_only {
			scene.request(description, self.requested);
			self.last_request = Some(description);
			return;
		}
		self.requested += 1;
		self.views.insert(self.requested, description);
		scene.request(description, self.requested);
		self.last_request = Some(description);
	}

	/// The description to draw for `wanted`: the same, unless its window picture is beyond what a texture of the device can hold, when
	/// the zoom is lowered to the largest that fits (told on standard error each time the wanted zoom changes).
	pub fn fit_to_texture_limit(
		&mut self,
		wanted: ViewDescription,
		limit: u32,
	) -> ViewDescription {
		// pzr:dev D054 a zoom whose picture is larger than the device's texture limit is shown at the largest zoom that fits, never panics
		let fitted = fit_view_to_limit(wanted, limit);
		if fitted.zoom == wanted.zoom {
			self.capped_zoom = None;
		} else if self.capped_zoom != Some(wanted.zoom) {
			self.capped_zoom = Some(wanted.zoom);
			eprintln!(
				"window: zoom {} needs a picture larger than the GPU's texture limit of {limit}; shown at zoom {:.3}",
				wanted.zoom, fitted.zoom
			);
		}
		fitted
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

/// The played character as the picture draws it this frame: where it stands (the place between its last two updates, not the camera's)
/// and the way it faces (radians of the direction `(east, south)`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DrawnCharacter {
	pub place: FollowedPosition,
	pub facing: f64,
}

/// What the scene thread must draw for the camera: the view centred on `camera`, which an aim pan moves away from the played character.
/// With nobody played the scene's own facing is drawn and no character stands anywhere.
pub fn describe(
	camera: FollowedPosition,
	zoom: f64,
	start: &ViewStart,
	window: (u32, u32),
	played: Option<DrawnCharacter>,
) -> ViewDescription {
	ViewDescription {
		player: 0,
		camera,
		facing: played.map_or(start.facing, |character| eight_way_facing(character.facing)),
		zoom,
		target_size: window,
		lighting: start.lighting,
		character_place: played.map(|character| character.place),
		pose_serial: 0,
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
/// that is what is shown already. Only exact pictures are ever composed. With the show comes the place its camera looked at.
pub fn picture_to_show(
	state: &mut SceneState,
	rules: &RenderRules,
	display: &mut Display,
	composed: &mut Option<ComposedFrom>,
	marker: &[MarkerDraw],
) -> Option<(Show, FollowedPosition)> {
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
		marker: marker.to_vec(),
	};
	if composed.as_ref() == Some(&from) {
		return None;
	}
	let show = Show {
		canvas: canvas.texture.clone(),
		origin: ((picture.left - canvas.area.left) as u32, (picture.top - canvas.area.top) as u32),
		picture: (picture.width as u32, picture.height as u32),
		window,
		rules: rules_for_zoom(rules, description.zoom),
		target: display.picture_target().clone(),
		marker: marker.to_vec(),
	};
	*composed = Some(from);
	let shown = *request;
	let camera = description.camera;
	state.views.retain(|number, _| *number >= shown);
	Some((show, camera))
}

#[cfg(test)]
mod tests {
	use pz_render_shared::scene::Facing;
	use pz_render_shared::view::Lighting;

	use super::*;

	fn start() -> ViewStart {
		ViewStart {
			shot_name: "test".to_owned(),
			camera: FollowedPosition {
				x: 10.5,
				y: 10.5,
				level: 0.0,
			},
			facing: Facing::South,
			zoom: 1.0,
			lighting: Lighting::FieldOfView,
		}
	}

	fn described(facing: Option<f64>) -> ViewDescription {
		describe(
			start().camera,
			1.0,
			&start(),
			(640, 360),
			facing.map(|facing| DrawnCharacter {
				place: start().camera,
				facing,
			}),
		)
	}

	/// The view the scene thread draws takes the facing of the played character: turning the player changes the description, and the
	/// scene's own facing is kept when nobody is played.
	#[test]
	fn the_played_characters_facing_reaches_the_view_description() {
		assert_eq!(described(None).facing, Facing::South);
		assert_eq!(described(Some(std::f64::consts::PI)).facing, Facing::West);
		assert_eq!(described(Some(-std::f64::consts::FRAC_PI_2)).facing, Facing::North);
		assert_ne!(described(Some(0.0)), described(Some(std::f64::consts::PI)));
	}

	/// Only a played character is drawn: the viewer with nobody played asks for no character in the picture.
	#[test]
	fn a_character_is_drawn_only_when_one_is_played() {
		assert!(described(Some(0.0)).character_place.is_some());
		assert!(described(None).character_place.is_none());
	}

	/// A panned view is centred away from the character, and the description keeps the two apart: the camera is the pan's centre, the
	/// character stays where it stands.
	#[test]
	fn a_panned_view_keeps_the_character_where_it_stands() {
		let character = FollowedPosition {
			x: 10.5,
			y: 10.5,
			level: 0.0,
		};
		let panned = FollowedPosition {
			x: 14.0,
			y: 9.0,
			level: 0.0,
		};
		let view = describe(
			panned,
			1.0,
			&start(),
			(640, 360),
			Some(DrawnCharacter {
				place: character,
				facing: 0.0,
			}),
		);
		assert_eq!(view.camera, panned);
		assert_eq!(view.character_place, Some(character));
	}
}
