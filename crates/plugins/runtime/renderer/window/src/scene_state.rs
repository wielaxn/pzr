//! What the main thread knows of the scene thread: the cameras asked for, the canvases it has drawn, and the picture each pass shows.
//!
//! The picture of a pass is made for the camera of that pass. The newest canvas is moved by whole pixels to the part that camera shows
//! (`canvas_move`), and the played character's 3D body, which the canvas leaves out while the camera moves, is drawn over it at its place in that
//! pass (`body_at_show`). The scene thread's answers only correct what the move cannot give. A canvas that holds the body, drawn for a camera at
//! rest, is shown as it is, for the camera it was answered for: the exact picture. spec/render/window-pacing.md (WP6, WP7).

use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};

use pz_render_shared::aim_marker::MarkerDraw;
use pz_render_shared::character_model::CharacterLook;
use pz_render_shared::ecs::resources::gpu::Show;
use pz_render_shared::ecs::resources::played_body::PlayedBody;
use pz_render_shared::frame::WorldRect;
use pz_render_shared::lighting::LiveClimate;
use pz_render_shared::lighting::vision_shadow::{VisionShadow, polygon_for_view_looking};
use pz_render_shared::projection::FollowedPosition;
use pz_render_shared::rules::RenderRules;
use pz_render_shared::types::body_to_draw::BodyToDraw;
use pz_render_shared::types::canvas::Canvas;
use pz_render_shared::types::flagged_view::FlaggedView;
use pz_render_shared::types::posed_body::PosedBody;
use pz_render_shared::types::vision_casters::VisionCasters;
use pz_render_shared::view::{ViewDescription, ViewStart};
use pz_render_shared::weather::{LiveWeather, PartOfCanvas, WeatherFrame};

use crate::display::Display;
use crate::logic::body_at_show::{body_for_pass, placement_at_window_scale, placement_for_pass};
use crate::logic::canvas_move::{
	canvas_can_be_moved, canvas_holds_character, character_stands_as_it_did, part_origin,
};
use crate::logic::eight_way_facing::eight_way_facing;
use crate::logic::fade_clock::FRAME_AT_THE_DEFAULT_RATE;
use crate::logic::other_bodies::{OtherBodies, insert_by_depth};
use crate::logic::summary::RunSummary;
use crate::logic::texture_fit::fit_view_to_limit;
use crate::logic::timing::TimingLog;
use crate::logic::zoom_rules::{bodies_at_the_windows_scale, rules_for_zoom};
use crate::scene_thread::{SceneMessage, SceneThread};

// fitted: 0.1 s chosen by hand, no run measured it (about 7 passes at 72 Hz, long enough that a step between two updates does not end the motion);
// replace with a rule when found.
/// How long the camera and the character must have stood still before the pictures are asked for with the body in the canvas (the exact picture
/// of a camera at rest) and not left to the window to draw.
pub const REST_AFTER_MOTION: Duration = Duration::from_millis(100);
// fitted: 3 chosen by hand (the newest, and two that may reach what a window-sized newest one does not); not measured; replace with a rule when found.
/// How many of the canvases the scene thread drew are kept to show passes from.
const CANVASES_KEPT: usize = 3;
/// How long after the weather stopped being drawn the pictures are still composed anew each pass: the layers fade out by their steps (200 updates of
/// the stock, about 8 seconds at the stock's rate), and a picture that is not composed again would hold the rain where it was.
const WEATHER_FADE_OUT: Duration = Duration::from_secs(12);
/// The pose serial a request carries while the window draws the body: the pose changes every update, and none of them may ask for a picture.
pub const BODY_AT_SHOW_SERIAL: u64 = u64::MAX;

/// Whether two looks are the same look: both none, or one allocation.
fn same_look(
	first: &Option<Arc<CharacterLook>>,
	second: &Option<Arc<CharacterLook>>,
) -> bool {
	match (first, second) {
		(None, None) => true,
		(Some(first), Some(second)) => Arc::ptr_eq(first, second),
		_ => false,
	}
}

/// What the picture on the screen was made from, so a pass that changes none of it shows nothing new. The aim marker and the bodies drawn over
/// the canvas are part of it: a pointer that moved, a pose or a place that changed makes a new picture.
#[derive(Debug, Clone, PartialEq)]
pub struct ComposedFrom {
	canvas: u64,
	/// Where the part starts in the canvas.
	origin: (u32, u32),
	/// The size of the part in canvas pixels: a zoom step changes it while the origin may stay.
	picture: (u32, u32),
	window: (u32, u32),
	/// The window pixels the part sits right of its whole pixel, when it is zoomed in by a whole number.
	phase: (i32, i32),
	marker: Vec<MarkerDraw>,
	/// The signature of each body drawn over the part.
	bodies: Vec<u64>,
	/// What the polygon laid over the part was cast from: the view of the part, the casters it was read over and the look it was cast along.
	polygon: Option<PolygonSignature>,
	/// The pass the picture was composed in while the weather runs: the layers move every pass, so each pass composes anew (none: no weather).
	weather_pass: Option<u64>,
	/// The season tint of the whole picture it was composed with.
	season_tint: f32,
}

/// Where a shown picture came from: a canvas moved to the camera of the pass, or the picture the scene thread answered for its own camera.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PictureSource {
	MovedCanvas,
	AnsweredCanvas,
}

impl PictureSource {
	/// The word the frame trace writes.
	pub fn name(self) -> &'static str {
		match self {
			PictureSource::MovedCanvas => "moved",
			PictureSource::AnsweredCanvas => "answered",
		}
	}
}

/// A picture ready to be put on the picture texture, and what the frame trace says of it.
pub struct PictureToShow {
	pub show: Show,
	/// The place the picture's camera looked at.
	pub camera: FollowedPosition,
	pub source: PictureSource,
	/// Passes between the ask of the camera the picture is made for and now: 0 for a canvas moved to the camera of this pass.
	pub picture_age_passes: u64,
	/// Passes between the ask of the canvas's request and now: how stale what the canvas holds is.
	pub canvas_age_passes: u64,
	/// The number of the newest request the canvas under the picture is exact for.
	pub request: u64,
	/// The number of the canvas under the picture.
	pub canvas: u64,
}

/// The camera asked for, with what the window decided about the body when it asked, and the pass of the ask.
#[derive(Debug, Clone, Copy)]
struct AskedView {
	description: ViewDescription,
	/// The window draws the 3D body itself: the canvas for this request leaves it out.
	body_left: bool,
	pass: u64,
	/// The number of the request.
	request: u64,
}

/// The newest canvas the scene thread drew, and what it is exact for.
struct DrawnCanvas {
	canvas: Canvas,
	/// The newest request the canvas is exact for, as it was asked.
	made_for: AskedView,
}

/// Where the camera and the character were in the last pass and when they last moved: whether the pictures are being asked for in motion.
#[derive(Default)]
struct Motion {
	last_places: Option<(FollowedPosition, Option<FollowedPosition>)>,
	last_moved: Option<Instant>,
	last_pass: Option<Instant>,
}

/// What the loop knows of the scene thread.
#[derive(Default)]
pub struct SceneState {
	/// The newest canvases the scene thread has drawn, the newest last: a pass is shown from the newest that reaches its part (a canvas drawn
	/// as small as the window, when a larger one would not agree with it, reaches no later camera).
	canvases: Vec<DrawnCanvas>,
	/// The cameras asked for that no newer answer has passed, by request number.
	views: HashMap<u64, AskedView>,
	/// Requests made so far.
	requested: u64,
	/// The newest request the scene thread has answered, and the canvas that is exact for its camera.
	exact: Option<(u64, Canvas)>,
	last_request: Option<(ViewDescription, bool)>,
	/// The revision of the game's world as the pass found it, and as the last request was made: a world that changed under the same camera is drawn again.
	world_revision: u64,
	last_world_revision: u64,
	floor_items_revision: u64,
	last_floor_items_revision: u64,
	object_swings_revision: u64,
	last_object_swings_revision: u64,
	object_highlights_revision: u64,
	last_object_highlights_revision: u64,
	/// The sky of the game as the pass found it, and as the last request was made: a sky that changed under the same camera is drawn again.
	live_climate: Option<LiveClimate>,
	last_live_climate: Option<LiveClimate>,
	/// The look of the played body as the last request saw it (kept, so a new look is never taken for it by an address): a character that put on a coat or took
	/// an item in its hand under the same camera and the same pose is drawn again, for the body's meshes come from the picture the scene thread draws.
	last_look: Option<Arc<CharacterLook>>,
	/// The weather of the game as the pass found it, and the time until which the pictures are composed each pass for it.
	live_weather: Option<LiveWeather>,
	weather_until: Option<Instant>,
	/// Passes that asked so far.
	passes: u64,
	/// The camera of the pass being shown: what the picture is made for.
	pass_view: Option<ViewDescription>,
	/// How the played character's body stands in the pass being shown: its pose and angle.
	played: PlayedBody,
	/// The body of the played character with its meshes and skeleton, as the scene thread built it last: what the window draws the body from.
	body_template: Option<BodyToDraw>,
	/// The bodies of the game besides the played one, which every picture shown has the window draw over the canvas.
	others: OtherBodies,
	motion: Motion,
	/// The time of the last pass: the frame the requests of this pass stand for.
	pass_time: Duration,
	canvases_drawn: u64,
	whole_canvases_drawn: u64,
	frames_checked: u64,
	frames_inexact: u64,
	/// The zoom the last cap to the texture limit asked for, so each new cap is told once.
	capped_zoom: Option<f64>,
	/// What blocks the character's sight around the camera the scene thread last served: the polygon of each pass is cast from it.
	casters: Option<Arc<VisionCasters>>,
	/// The fade value of the most faded tree in the newest answer, for the frame trace.
	tree_probe: Option<f32>,
}

impl SceneState {
	/// Notes the camera of this pass: it is the one the picture is made for. Returns whether the camera or the character moved in the last
	/// [`REST_AFTER_MOTION`] (the pictures are then made in motion).
	pub fn begin_pass(
		&mut self,
		description: &ViewDescription,
		played: &PlayedBody,
		now: Instant,
	) -> bool {
		self.passes += 1;
		self.pass_time = self
			.motion
			.last_pass
			.map_or(FRAME_AT_THE_DEFAULT_RATE, |last| now.duration_since(last));
		self.motion.last_pass = Some(now);
		self.pass_view = Some(*description);
		self.played = played.clone();
		let places = (description.camera, description.character_place);
		if self.motion.last_places.is_some_and(|last| last != places) {
			self.motion.last_moved = Some(now);
		}
		self.motion.last_places = Some(places);
		self.motion.last_moved.is_some_and(|moved| now.duration_since(moved) < REST_AFTER_MOTION)
	}

	/// Takes the list of the game's bodies besides the played one; each is drawn over the pictures shown from now on.
	pub fn note_other_bodies(
		&mut self,
		install: &std::path::Path,
		bodies: &[pz_render_shared::types::other_body::OtherBody],
	) {
		self.others.set(install, bodies);
	}

	/// The fade value of the most faded tree in the newest answer, for the frame trace.
	pub fn tree_probe(&self) -> Option<f32> {
		self.tree_probe
	}

	/// The number of the newest request asked for, for the frame trace.
	pub fn request_asked(&self) -> u64 {
		self.requested
	}

	/// The zoom of the description asked for last (after the cap to the texture limit), for the frame trace.
	pub fn zoom_asked(&self) -> Option<f64> {
		self.last_request.map(|(description, _)| description.zoom)
	}

	/// Whether the window can draw the played character's body itself: the scene thread has said what the body is made of.
	pub fn can_draw_the_body(&self) -> bool {
		self.body_template.is_some()
	}

	/// The season tint of the whole picture the played game's climate gives (`lighting.md` Li13); none when no game's climate is held.
	pub fn season_tint(&self) -> f32 {
		self.live_climate.map_or(0.0, |climate| climate.season_tint())
	}

	/// Notes how many edits the game's world has had: an edit (an opened door) is drawn at the next request.
	pub fn note_world_revision(
		&mut self,
		revision: u64,
	) {
		self.world_revision = revision;
	}

	/// Notes the revision of the list of highlighted objects: a change is drawn at the next request.
	pub fn note_object_highlights(
		&mut self,
		revision: u64,
	) {
		self.object_highlights_revision = revision;
	}

	/// Notes the revision of the list of items lying on the game's squares: a change is drawn at the next request.
	pub fn note_floor_items(
		&mut self,
		revision: u64,
	) {
		self.floor_items_revision = revision;
	}

	/// Notes the revision of the list of doors swinging in the game: a change is drawn at the next request.
	pub fn note_object_swings(
		&mut self,
		revision: u64,
	) {
		self.object_swings_revision = revision;
	}

	/// Notes the sky the game holds now: a change of the light of the day is drawn at the next request.
	pub fn note_live_climate(
		&mut self,
		climate: Option<LiveClimate>,
	) {
		self.live_climate = climate;
	}

	/// Notes the weather the game holds in this pass: while it draws anything, and for a while after, each pass composes its picture anew (the layers
	/// move by the time between passes).
	// pzr:dev D1001 each pass composes anew while the weather draws anything and for 12 seconds after, so the layers move and fade out between canvases
	pub fn note_live_weather(
		&mut self,
		weather: Option<LiveWeather>,
		now: Instant,
	) {
		self.live_weather = weather;
		if weather.is_some_and(|weather| weather.is_drawn()) {
			self.weather_until = Some(now + WEATHER_FADE_OUT);
		}
	}

	/// The weather frame to lay over `part` of the canvas `canvas`, when the weather runs or is still fading out and the canvas holds its facts.
	fn weather_over(
		&self,
		canvas: &Canvas,
		part: &PartOfCanvas,
	) -> Option<Arc<WeatherFrame>> {
		let live = self.live_weather?;
		let still_drawn = self.weather_until.is_some_and(|until| Instant::now() < until);
		if !still_drawn {
			return None;
		}
		Some(Arc::new(canvas.weather.as_ref()?.over_part(&live, part)))
	}

	/// Asks the scene thread to draw `description` unless it is the camera asked for last over the same world and sky. `body_left` says the window draws
	/// the 3D body itself.
	pub fn request_if_changed(
		&mut self,
		scene: &SceneThread,
		description: ViewDescription,
		body_left: bool,
	) {
		let scene_changed = self.last_world_revision != self.world_revision
			|| self.last_floor_items_revision != self.floor_items_revision
			|| self.last_object_swings_revision != self.object_swings_revision
			|| self.last_object_highlights_revision != self.object_highlights_revision
			|| self.last_live_climate != self.live_climate
			|| !same_look(&self.last_look, &self.played.look);
		if self.last_request == Some((description, body_left)) && !scene_changed {
			return;
		}
		self.last_world_revision = self.world_revision;
		self.last_floor_items_revision = self.floor_items_revision;
		self.last_object_swings_revision = self.object_swings_revision;
		self.last_object_highlights_revision = self.object_highlights_revision;
		self.last_live_climate = self.live_climate;
		self.last_look.clone_from(&self.played.look);
		// A change of the body's pose alone is asked again under the same number: the picture shown stays exact for the camera, and the new pose
		// shows when the scene thread has drawn it (an animated body changes every update, and a thread that is slower than that would never
		// answer the newest request).
		let pose_only = !scene_changed
			&& self.last_request.is_some_and(|(last, last_left)| {
				last_left == body_left
					&& last
						== ViewDescription {
							pose_serial: last.pose_serial,
							..description
						}
			});
		if pose_only {
			scene.request(description, self.requested, body_left, self.pass_time);
			self.last_request = Some((description, body_left));
			return;
		}
		self.requested += 1;
		self.views.insert(
			self.requested,
			AskedView {
				description,
				body_left,
				pass: self.passes,
				request: self.requested,
			},
		);
		scene.request(description, self.requested, body_left, self.pass_time);
		self.last_request = Some((description, body_left));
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

	/// The newest canvas, moved to the camera of this pass, with the bodies drawn over it; `None` when the canvas cannot stand in for the pass
	/// (it holds the character, was made for another floor or zoom, or does not reach the part).
	fn moved_picture(
		&self,
		window: (u32, u32),
		rules: &RenderRules,
	) -> Option<Candidate> {
		let pass = self.pass_view?;
		if pass.target_size != window {
			return None;
		}
		// pzr:dev D220 each pass shows the newest canvas that reaches its part, moved to the pass's own camera; the cut and the light of an earlier camera stay until the answer corrects them
		let drawn =
			self.canvases.iter().rev().find(|drawn| self.can_show_moved(drawn, &pass, rules))?;
		Some(self.candidate(
			&drawn.canvas,
			&drawn.made_for,
			&pass,
			PictureSource::MovedCanvas,
			rules,
		))
	}

	/// Whether the pass can be shown from the canvas: it reaches the pass's part on the same floor and light, and either holds no character or
	/// holds one that stands as it did when the canvas was asked for.
	fn can_show_moved(
		&self,
		drawn: &DrawnCanvas,
		pass: &ViewDescription,
		rules: &RenderRules,
	) -> bool {
		let made_for = &drawn.made_for;
		let holds_character = canvas_holds_character(
			&made_for.description,
			made_for.body_left,
			self.can_draw_the_body(),
			rules,
		);
		// pzr:dev D237 a canvas that holds the played character is shown moved while the character stands where and as it stood when the canvas was asked for; its pose is as old as the canvas
		(!holds_character || character_stands_as_it_did(&made_for.description, pass))
			&& canvas_can_be_moved(&drawn.canvas.area, &made_for.description, pass)
	}

	/// The picture the scene thread answered for its own camera: the newest answered request's canvas, shown as it was asked for.
	fn answered_picture(
		&self,
		window: (u32, u32),
		rules: &RenderRules,
	) -> Option<Candidate> {
		let (request, canvas) = self.exact.as_ref()?;
		let asked = self.views.get(request)?;
		let picture = asked.description.picture_area();
		if asked.description.target_size != window || !canvas.area.contains(&picture) {
			return None;
		}
		Some(self.candidate(
			canvas,
			asked,
			&asked.description,
			PictureSource::AnsweredCanvas,
			rules,
		))
	}

	/// The part of `canvas` that `shown_for` looks at, with the bodies the canvas left out drawn at the places of `shown_for`.
	fn candidate(
		&self,
		canvas: &Canvas,
		canvas_asked: &AskedView,
		shown_for: &ViewDescription,
		source: PictureSource,
		rules: &RenderRules,
	) -> Candidate {
		let picture = shown_for.picture_area();
		Candidate {
			canvas: canvas.clone(),
			picture,
			shown_for: *shown_for,
			source,
			age_passes: self.passes.saturating_sub(canvas_asked.pass),
			request: canvas_asked.request,
			bodies: self.bodies_over(canvas_asked, shown_for, &picture, rules),
		}
	}

	/// What the polygon of a pass is cast from, for the check that nothing new is to be shown: the view, the casters and the look, none when no polygon is cast.
	fn polygon_signature(
		&self,
		shown_for: &ViewDescription,
	) -> Option<PolygonSignature> {
		let casters = self.casters.as_ref()?;
		(shown_for.has_character() && !shown_for.lighting.is_off()).then_some((
			*shown_for,
			Arc::as_ptr(casters) as usize,
			self.played.view_axis,
		))
	}

	/// The vision polygon cast for the camera and the character of `shown_for` (the canvas holds none): the window puts it over the part it shows,
	/// so it stands where the character is in that pass and moves with him.
	fn polygon_over(
		&self,
		shown_for: &ViewDescription,
	) -> Option<Arc<VisionShadow>> {
		// pzr:dev D223 the vision polygon is cast for the camera and the character of each pass and laid over the part of the canvas shown, not drawn into the canvas, so it neither lags the character nor makes a canvas disagree with the exact picture
		polygon_for_view_looking(shown_for, self.casters.as_ref()?, self.played.view_axis)
	}

	/// The bodies the window draws over the part: the played character's when the canvas leaves it out, and the game's other bodies, which no canvas holds.
	fn bodies_over(
		&self,
		canvas_asked: &AskedView,
		shown_for: &ViewDescription,
		picture: &WorldRect,
		rules: &RenderRules,
	) -> Vec<PosedBody> {
		if !rules.character_model_3d {
			return Vec::new();
		}
		let at_window_scale = bodies_at_the_windows_scale(rules, shown_for.zoom);
		let mut bodies = self.others.over(
			picture,
			at_window_scale.then(|| shown_for.body_camera_remainder()),
		);
		if let Some(played) = self.played_body_over(canvas_asked, shown_for, picture, at_window_scale) {
			// the played body stands among the others by the same depth key: a body nearer the viewer is drawn over it, one farther is drawn under it
			insert_by_depth(&mut bodies, played);
		}
		bodies
	}

	/// The played character's body, when the canvas leaves it out and the character stands in the view.
	fn played_body_over(
		&self,
		canvas_asked: &AskedView,
		shown_for: &ViewDescription,
		picture: &WorldRect,
		at_window_scale: bool,
	) -> Option<PosedBody> {
		let (Some(template), Some(place)) = (&self.body_template, shown_for.character_place) else {
			return None;
		};
		if !canvas_asked.body_left {
			return None;
		}
		// pzr:dev D221 while the camera moves the window draws the 3D body over the canvas at its place in the pass, hidden by the canvas's nearer sprites; the exact canvas holds the body again at rest
		let placement = if at_window_scale {
			placement_at_window_scale(place, picture, &self.played, shown_for.facing, shown_for.body_camera_remainder())
		} else {
			placement_for_pass(place, picture, &self.played, shown_for.facing)
		};
		Some(body_for_pass(template, place, placement, &self.played))
	}
}

/// The view, the casters (by address) and the look a polygon was cast from.
type PolygonSignature = (ViewDescription, usize, Option<(f64, f64)>);

/// A canvas, the part of it a pass shows, and the bodies to draw over the part.
struct Candidate {
	canvas: Canvas,
	picture: WorldRect,
	shown_for: ViewDescription,
	source: PictureSource,
	age_passes: u64,
	/// The number of the request the canvas is exact for.
	request: u64,
	bodies: Vec<PosedBody>,
}

/// The played character as the picture draws it this frame: where it stands (the place between its last two updates, not the camera's)
/// and the way it faces (radians of the direction `(east, south)`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DrawnCharacter {
	pub place: FollowedPosition,
	pub facing: f64,
	/// The view the character's flags were last worked out from (see [`PlayedPlace::flagged`](crate::play::PlayedPlace)).
	pub flagged: Option<FlaggedView>,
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
		flagged: played.and_then(|character| character.flagged),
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
				timing: answered,
			} => {
				state.canvases_drawn += 1;
				state.whole_canvases_drawn += u64::from(canvas.whole);
				state.note_answer(request, Some(canvas));
				if let Some(log) = timing.as_mut() {
					log.canvas_built(steps, answer, check_steps, answered);
				}
			}
			SceneMessage::Verified {
				request,
				check,
				steps,
				timing: answered,
			} => {
				state.note_answer(request, None);
				if let Some(log) = timing.as_mut() {
					log.canvas_checked(check, steps, answered);
				}
			}
			SceneMessage::Casters(casters) => state.casters = casters,
			SceneMessage::TreeProbe(probe) => state.tree_probe = probe,
			SceneMessage::Body(template) => state.body_template = template,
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

impl SceneState {
	/// The scene thread answered `request`: with a new canvas, or by saying the canvas it holds is exact for the camera.
	fn note_answer(
		&mut self,
		request: u64,
		new_canvas: Option<Canvas>,
	) {
		let Some(asked) = self.views.get(&request).copied() else {
			return;
		};
		let new_canvas_made = new_canvas.is_some();
		let canvas = match (new_canvas, self.canvases.last()) {
			(Some(canvas), _) => canvas,
			(None, Some(newest)) => newest.canvas.clone(),
			(None, None) => return,
		};
		self.exact = Some((request, canvas.clone()));
		if new_canvas_made {
			self.canvases.push(DrawnCanvas {
				canvas,
				made_for: asked,
			});
			if self.canvases.len() > CANVASES_KEPT {
				self.canvases.remove(0);
			}
		} else if let Some(newest) = self.canvases.last_mut() {
			newest.made_for = asked;
		}
		self.views.retain(|number, _| *number >= request);
	}
}

/// The part of the canvas that is exact for the camera of this pass, to be put through the final pass into the picture texture, unless that is
/// what is shown already. With the show comes the place its camera looked at.
pub fn picture_to_show(
	state: &SceneState,
	rules: &RenderRules,
	display: &mut Display,
	composed: &mut Option<ComposedFrom>,
	marker: &[MarkerDraw],
) -> Option<PictureToShow> {
	let window = display.size();
	let candidate =
		state.moved_picture(window, rules).or_else(|| state.answered_picture(window, rules))?;
	let canvas_number = candidate.canvas.number;
	let from = ComposedFrom {
		canvas: canvas_number,
		origin: part_origin(&candidate.canvas.area, &candidate.picture),
		picture: (candidate.picture.width as u32, candidate.picture.height as u32),
		window,
		phase: candidate.shown_for.picture_phase(),
		marker: marker.to_vec(),
		bodies: candidate.bodies.iter().map(|body| body.signature).collect(),
		polygon: state.polygon_signature(&candidate.shown_for),
		weather_pass: None,
		season_tint: state.season_tint(),
	};
	let weather = state.weather_over(
		&candidate.canvas,
		&PartOfCanvas {
			origin: from.origin,
			picture: from.picture,
			camera_offset: (candidate.picture.left as f32, candidate.picture.top as f32),
			zoom: candidate.shown_for.zoom as f32,
		},
	);
	let from = ComposedFrom {
		weather_pass: weather.as_ref().map(|_| state.passes),
		..from
	};
	if composed.as_ref() == Some(&from) {
		return None;
	}
	let show = Show {
		canvas: candidate.canvas.texture.clone(),
		depth: candidate.canvas.depth.clone(),
		origin: from.origin,
		picture: from.picture,
		window,
		phase: from.phase,
		rules: rules_for_zoom(rules, candidate.shown_for.zoom),
		target: display.picture_target().clone(),
		polygon: state.polygon_over(&candidate.shown_for),
		marker: marker.to_vec(),
		bodies: candidate.bodies,
		weather,
		season_tint: from.season_tint,
		outlines: candidate.canvas.outlines,
		zoom: candidate.shown_for.zoom as f32,
	};
	*composed = Some(from);
	let picture_age_passes = match candidate.source {
		PictureSource::MovedCanvas => 0,
		PictureSource::AnsweredCanvas => candidate.age_passes,
	};
	Some(PictureToShow {
		show,
		camera: candidate.shown_for.camera,
		source: candidate.source,
		picture_age_passes,
		canvas_age_passes: candidate.age_passes,
		request: candidate.request,
		canvas: canvas_number,
	})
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

	fn described_at(x: f64) -> ViewDescription {
		let place = FollowedPosition {
			x,
			y: 10.5,
			level: 0.0,
		};
		describe(
			place,
			1.0,
			&start(),
			(640, 360),
			Some(DrawnCharacter {
				place,
				facing: 0.0,
				flagged: None,
			}),
		)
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
				flagged: None,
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

	/// The pictures are asked for in motion from the first pass that sees the camera or the character move until the camera and the character have
	/// stood still for [`REST_AFTER_MOTION`]: the exact picture of a camera at rest is asked for after that.
	#[test]
	fn the_pictures_are_asked_for_in_motion_until_the_camera_has_rested() {
		let mut state = SceneState::default();
		let played = PlayedBody::default();
		let at = described_at;
		let start = Instant::now();
		assert!(
			!state.begin_pass(&at(10.5), &played, start),
			"the first pass has nothing before it"
		);
		assert!(
			state.begin_pass(&at(10.6), &played, start + Duration::from_millis(10)),
			"a step is motion"
		);
		assert!(
			state.begin_pass(&at(10.6), &played, start + Duration::from_millis(50)),
			"still within the rest time"
		);
		assert!(
			!state.begin_pass(&at(10.6), &played, start + Duration::from_millis(120)),
			"rested: the camera has stood still for the rest time"
		);
		assert!(
			state.begin_pass(&at(10.7), &played, start + Duration::from_millis(130)),
			"and moves again"
		);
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
				flagged: None,
			}),
		);
		assert_eq!(view.camera, panned);
		assert_eq!(view.character_place, Some(character));
	}
}
