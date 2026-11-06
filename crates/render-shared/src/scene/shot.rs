//! The shots of a scene: the scene itself, or one per phase (docs/dev/tool-formats.md, section 1.1, "Phases").

use serde_json::{Map, Value, json};

use super::objects::{ExtraTile, Probe, SceneObject, VisRequest};
use super::{Facing, SceneFile};
use crate::view::ViewDescription;

/// The name a shot made from a view description has, and the hour and weather its settings carry (only the sidecar reads them).
const VIEW_NAME: &str = "view";
const VIEW_HOUR: f64 = 12.0;
const VIEW_WEATHER: &str = "clear";

/// The debug option that switches lighting off.
pub const DEBUG_NO_LIGHTING: &str = "FBORenderChunk.NoLighting";
/// The debug option that draws the vision polygon.
pub const DEBUG_VISION_POLYGON: &str = "FBORenderChunk.RenderVisionPolygon";

/// Whether the player is drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlayerMode {
	Hidden,
	Visible,
}

impl PlayerMode {
	fn word(self) -> &'static str {
		match self {
			PlayerMode::Hidden => "hidden",
			PlayerMode::Visible => "visible",
		}
	}
}

/// What a phase may replace in the scene, and the tiles it adds.
#[derive(Debug, Clone, PartialEq)]
pub struct PhaseSpec {
	pub name: String,
	pub zoom: Option<f64>,
	pub ox: Option<f64>,
	pub oy: Option<f64>,
	pub player: Option<PlayerMode>,
	pub tiles: Vec<ExtraTile>,
}

/// The settings that decide one picture.
#[derive(Debug, Clone, PartialEq)]
pub struct ShotSettings {
	pub x: i32,
	pub y: i32,
	pub z: i32,
	pub ox: f64,
	pub oy: f64,
	pub facing: Facing,
	pub zoom: f64,
	pub hour: f64,
	pub weather: String,
	pub ui: bool,
	pub player: PlayerMode,
}

impl ShotSettings {
	/// The player's exact position: the square plus the place inside it.
	pub fn player_position(&self) -> (f64, f64) {
		(f64::from(self.x) + self.ox, f64::from(self.y) + self.oy)
	}
}

/// Where a shot sits among the phases of its scene.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PhaseInfo {
	/// 1-based.
	pub number: usize,
	pub name: String,
	pub count: usize,
	pub tile_count: usize,
}

/// One picture to render: a scene, or one phase of it.
#[derive(Debug, Clone)]
pub struct Shot {
	pub scene_name: String,
	/// `<scene>` or `<scene>__<phase>`: the output file stem.
	pub shot_name: String,
	pub phase: Option<PhaseInfo>,
	pub settings: ShotSettings,
	pub settle_frames: u32,
	pub objects: Vec<SceneObject>,
	pub probes: Vec<Probe>,
	pub vis: Option<VisRequest>,
	/// Tiles drawn for this shot only (the phase's `tiles`).
	pub extra_tiles: Vec<ExtraTile>,
	pub debug_options: std::collections::BTreeMap<String, bool>,
	pub climate: std::collections::BTreeMap<String, f64>,
	scene_keys: Map<String, Value>,
	/// The scene's own `ox` and `oy`: the stock sidecar keeps these even when a phase moves the player.
	scene_place: (f64, f64),
}

impl SceneFile {
	/// The shots of the scene: one per phase when there are several, else the scene alone (a scene with one phase
	/// is named like a scene with none, as the stock screenshot oracle names it).
	pub fn shots(&self) -> Vec<Shot> {
		if self.phases.is_empty() {
			return vec![self.shot(self.name.clone(), None, self.settings.clone(), Vec::new())];
		}
		let count = self.phases.len();
		self.phases
			.iter()
			.enumerate()
			.map(|(index, phase)| {
				let mut settings = self.settings.clone();
				settings.zoom = phase.zoom.unwrap_or(settings.zoom);
				settings.ox = phase.ox.unwrap_or(settings.ox);
				settings.oy = phase.oy.unwrap_or(settings.oy);
				settings.player = phase.player.unwrap_or(settings.player);
				let info = PhaseInfo {
					number: index + 1,
					name: phase.name.clone(),
					count,
					tile_count: phase.tiles.len(),
				};
				let shot_name = match count {
					1 => self.name.clone(),
					_ if phase.name.is_empty() => format!("{}__{}", self.name, index + 1),
					_ => format!("{}__{}", self.name, phase.name),
				};
				self.shot(shot_name, Some(info), settings, phase.tiles.clone())
			})
			.collect()
	}

	fn shot(
		&self,
		shot_name: String,
		phase: Option<PhaseInfo>,
		settings: ShotSettings,
		tiles: Vec<ExtraTile>,
	) -> Shot {
		Shot {
			scene_name: self.name.clone(),
			shot_name,
			phase,
			settings,
			settle_frames: self.settle_frames,
			objects: self.objects.clone(),
			probes: self.probes.clone(),
			vis: self.vis,
			extra_tiles: tiles,
			debug_options: self.debug_options.clone(),
			climate: self.climate.clone(),
			scene_keys: self.raw.clone(),
			scene_place: (self.settings.ox, self.settings.oy),
		}
	}
}

impl Shot {
	/// The shot a view description stands for: the player at the camera's place, no scene objects, probes or extra tiles. The frame
	/// builders take a shot; a client never sees one.
	pub fn for_view(view: &ViewDescription) -> Shot {
		let (square_x, square_y) = (view.camera.x.floor(), view.camera.y.floor());
		let settings = ShotSettings {
			x: square_x as i32,
			y: square_y as i32,
			z: view.camera.level.floor() as i32,
			ox: view.camera.x - square_x,
			oy: view.camera.y - square_y,
			facing: view.facing,
			zoom: view.zoom,
			hour: VIEW_HOUR,
			weather: VIEW_WEATHER.to_owned(),
			ui: false,
			player: PlayerMode::Hidden,
		};
		Shot {
			scene_name: VIEW_NAME.to_owned(),
			shot_name: VIEW_NAME.to_owned(),
			phase: None,
			settings,
			settle_frames: 0,
			objects: Vec::new(),
			probes: Vec::new(),
			vis: None,
			extra_tiles: Vec::new(),
			debug_options: std::collections::BTreeMap::from([(
				DEBUG_NO_LIGHTING.to_owned(),
				view.lighting.is_off(),
			)]),
			climate: std::collections::BTreeMap::new(),
			scene_keys: Map::new(),
			scene_place: (view.camera.x - square_x, view.camera.y - square_y),
		}
	}

	/// Whether the scene switched lighting off.
	pub fn lighting_is_off(&self) -> bool {
		self.debug_options.get(DEBUG_NO_LIGHTING) == Some(&true)
	}

	/// The scene as resolved for this shot (sidecar key `scene`): the file's own keys, the defaults filled in, the
	/// phase's replacements of `zoom` and `player` (not of `ox` and `oy`, as the stock sidecar), then `name`,
	/// `resolution` and `shot_name`.
	pub fn resolved_scene(&self, resolution: &str) -> Value {
		let s = &self.settings;
		let mut scene = self.scene_keys.clone();
		let defaults = json!({
			"x": s.x, "y": s.y, "z": s.z, "zoom": s.zoom, "hour": s.hour, "weather": s.weather, "ui": s.ui,
			"player": s.player.word(), "facing": s.facing.letters(),
			"ox": self.scene_place.0, "oy": self.scene_place.1,
			"objects": scene.get("objects").cloned().unwrap_or(json!([])),
			"probes": scene.get("probes").cloned().unwrap_or(json!([])),
			"settle_frames": self.settle_frames,
			"name": self.scene_name, "resolution": resolution, "shot_name": self.shot_name,
		});
		if let Value::Object(entries) = defaults {
			scene.extend(entries);
		}
		Value::Object(scene)
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	const TEXT: &str = r#"{"x": 10, "y": 20, "zoom": 1.0, "phases": [
        {"name": "base"},
        {"name": "wide", "zoom": 2.0, "ox": 0.25},
        {"name": "wall", "tiles": [{"x": 11, "y": 21, "sprite": "w_0"}]}]}"#;

	#[test]
	fn a_scene_without_phases_is_one_shot_named_after_the_scene() {
		let shots = SceneFile::parse(r#"{"x": 1, "y": 2}"#, "plain")
			.unwrap()
			.shots();
		assert_eq!(shots.len(), 1);
		assert_eq!(shots[0].shot_name, "plain");
		assert!(shots[0].phase.is_none());
	}

	#[test]
	fn a_scene_with_one_phase_is_named_like_a_scene_without() {
		let shots = SceneFile::parse(r#"{"phases": [{"name": "lit"}]}"#, "r")
			.unwrap()
			.shots();
		assert_eq!(shots[0].shot_name, "r");
		assert_eq!(shots[0].phase.as_ref().unwrap().name, "lit");
	}

	#[test]
	fn each_phase_is_a_shot_named_scene_double_underscore_phase() {
		let shots = SceneFile::parse(TEXT, "r").unwrap().shots();
		let names: Vec<_> = shots.iter().map(|s| s.shot_name.as_str()).collect();
		assert_eq!(names, ["r__base", "r__wide", "r__wall"]);
		let info = shots[2].phase.as_ref().unwrap();
		assert_eq!((info.number, info.count, info.tile_count), (3, 3, 1));
	}

	#[test]
	fn a_phase_replaces_only_the_fields_it_names() {
		let shots = SceneFile::parse(TEXT, "r").unwrap().shots();
		assert_eq!(
			(
				shots[1].settings.zoom,
				shots[1].settings.ox,
				shots[1].settings.oy
			),
			(2.0, 0.25, 0.5)
		);
		assert_eq!(shots[0].settings.zoom, 1.0);
		assert_eq!(shots[2].extra_tiles.len(), 1);
	}

	#[test]
	fn the_resolved_scene_carries_the_phase_values_and_the_resolution() {
		let shot = &SceneFile::parse(TEXT, "r").unwrap().shots()[1];
		let scene = shot.resolved_scene("1280x720");
		assert_eq!(scene["zoom"], 2.0);
		assert_eq!(
			scene["ox"], 0.5,
			"a phase's ox is in the camera numbers, not in the scene"
		);
		assert_eq!(scene["facing"], "S");
		assert_eq!(scene["shot_name"], "r__wide");
		assert_eq!(scene["resolution"], "1280x720");
	}
}
