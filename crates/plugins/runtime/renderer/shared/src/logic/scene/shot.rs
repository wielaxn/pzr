//! The shots of a scene: the scene itself, or one per phase (docs/dev/tool-formats.md, section 1.1, "Phases").

use serde_json::{Map, Value, json};

use super::GlobalLightOverride;
use super::objects::{ExtraTile, Probe, SceneObject, VisRequest};
use super::{Facing, SceneFile};
use crate::types::flagged_view::FlaggedView;
use crate::view::ViewDescription;

/// The name a shot made from a view description has, and the hour and weather its settings carry (only the sidecar reads them).
const VIEW_NAME: &str = "view";
const VIEW_HOUR: f64 = 12.0;
const VIEW_WEATHER: &str = "clear";

/// The debug option that switches lighting off.
pub const DEBUG_NO_LIGHTING: &str = "FBORenderChunk.NoLighting";
/// The debug option that draws the vision polygon.
pub const DEBUG_VISION_POLYGON: &str = "FBORenderChunk.RenderVisionPolygon";

/// Whether the player is drawn, or there is no character at all (a free camera over the world).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlayerMode {
	Hidden,
	Visible,
	/// No character stands in the world: the picture is of a free camera, which a scene file cannot ask for.
	Absent,
	/// The played character stands there and is drawn as the placeholder capsule when the rule for it is on; hidden otherwise. A scene
	/// file cannot ask for it.
	Placeholder,
}

impl PlayerMode {
	fn word(self) -> &'static str {
		match self {
			PlayerMode::Hidden => "hidden",
			PlayerMode::Visible => "visible",
			PlayerMode::Absent => "absent",
			PlayerMode::Placeholder => "placeholder",
		}
	}
}

/// How a scene file draws the played character in its shots where the player is visible (scene key `character`): the harness then draws the
/// shot through the client's canvas path, with the character's rule on, instead of the stock-equal tile path that has no character.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CharacterDrawing {
	/// The stock's unclothed body through the 3D pass (`"body"`).
	Body,
	/// The placeholder capsule (`"capsule"`).
	Capsule,
}

/// What a phase may replace in the scene, and the tiles it adds.
#[derive(Debug, Clone, PartialEq)]
pub struct PhaseSpec {
	pub name: String,
	pub zoom: Option<f64>,
	pub ox: Option<f64>,
	pub oy: Option<f64>,
	/// The square the player (and with it the camera) stands on in this phase (`px`, `py`).
	pub square: Option<(i32, i32)>,
	pub player: Option<PlayerMode>,
	pub tiles: Vec<ExtraTile>,
	/// Climate float overrides this phase sets over the scene's.
	pub climate: std::collections::BTreeMap<String, f64>,
	/// Climate boolean overrides this phase sets over the scene's (`BOOL_IS_SNOW`).
	pub climate_flags: std::collections::BTreeMap<String, bool>,
	/// The snow target (0 to 100) this phase puts on the winter ground, or none (`snow`: a negative number switches it off).
	pub snow_target: Option<i32>,
	/// The exterior light colour this phase sets over the scene's.
	pub global_light: Option<GlobalLightOverride>,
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
	/// The view the player's flags were last worked out from, when the shot is of a played game (`ViewDescription::flagged`); a scene's shot has none.
	pub flagged: Option<FlaggedView>,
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
	/// The climate's boolean channels this shot sets (`BOOL_IS_SNOW`).
	pub climate_flags: std::collections::BTreeMap<String, bool>,
	/// The snow target of the winter ground, when this shot has snow on it (phase key `snow`, 1 to 100).
	pub snow_target: Option<i32>,
	/// A played game's shot: the picture's frame carries the world's facts for the weather (the fog rows, the player's building) under these
	/// options, whatever the channels say, and the window lays the layers over the part it shows. `None`: the scene's own climate decides.
	pub live_weather: Option<crate::weather::WeatherOptions>,
	/// The exterior colour of the climate's global light the scene sets by script, with its alpha.
	pub global_light: Option<GlobalLightOverride>,
	/// The state of light switches a golden run recorded, by square and level (`--stock-lights`): a switch not listed has the state the world
	/// gives it.
	pub switch_states: crate::lighting::SwitchStates,
	/// The room switches the scene does not list count as off (`--stock-lights`).
	pub rooms_start_dark: bool,
	/// The eight vertex colours of squares a golden run recorded, by square and level, as the game's packed colours (`--stock-vertices`): the
	/// picture's floors and walls then take them where the run lists the square, which isolates the draw of a wall from the rule that makes
	/// its vertex colours.
	pub stock_vertices: std::collections::BTreeMap<(i32, i32, i32), [u32; 8]>,
	scene_keys: Map<String, Value>,
	/// Where the camera looks, in squares, when that is not where the player stands (an aim pan moves the view away from the player); `None`:
	/// at the player. The settings' place is always the player's: the cut-away walls, the field of view, the tree fade and the character
	/// read it, the projection reads the request's camera.
	pub view_centre: Option<(f64, f64)>,
	/// How far above the level of the settings' place the character's feet are, in levels: a stairs lifts the character and a fall carries
	/// it between levels. 0 for a scene and for a character on a floor. The settings' level is the whole level the character is in.
	pub character_height: f64,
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
				if let Some((x, y)) = phase.square.filter(|_| self.phases_move_the_player()) {
					settings.x = x;
					settings.y = y;
				}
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
				let mut shot = self.shot(shot_name, Some(info), settings, phase.tiles.clone());
				shot.climate.extend(phase.climate.clone());
				shot.climate_flags.extend(phase.climate_flags.clone());
				shot.snow_target = phase.snow_target;
				shot.global_light = phase.global_light.or(shot.global_light);
				shot
			})
			.collect()
	}

	/// Whether the phases' `px` and `py` move the player and the camera with him (scene key `phase_square_moves_player`): off for the older scenes,
	/// whose pictures were made with the player at the scene's square in every phase.
	fn phases_move_the_player(&self) -> bool {
		self.raw.get("phase_square_moves_player").and_then(Value::as_bool).unwrap_or(false)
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
			climate_flags: Default::default(),
			snow_target: None,
			live_weather: None,
			global_light: self.global_light,
			switch_states: Default::default(),
			rooms_start_dark: false,
			stock_vertices: Default::default(),
			scene_keys: self.raw.clone(),
			view_centre: None,
			character_height: 0.0,
			scene_place: (self.settings.ox, self.settings.oy),
		}
	}
}

impl Shot {
	/// The shot a view description stands for: the player (or, for a view with no character, the stand-in) at the character's place, which
	/// is the camera's unless the view says otherwise, no scene objects, probes or extra tiles. The frame
	/// builders take a shot; a client never sees one.
	pub fn for_view(view: &ViewDescription) -> Shot {
		let place = view.character_place.unwrap_or(view.camera);
		let (square_x, square_y) = (place.x.floor(), place.y.floor());
		let settings = ShotSettings {
			x: square_x as i32,
			y: square_y as i32,
			z: place.level.floor() as i32,
			ox: place.x - square_x,
			oy: place.y - square_y,
			facing: view.facing,
			zoom: view.zoom,
			hour: VIEW_HOUR,
			weather: VIEW_WEATHER.to_owned(),
			ui: false,
			player: if view.has_character() && view.character_place.is_some() {
				PlayerMode::Placeholder
			} else if view.has_character() {
				PlayerMode::Hidden
			} else {
				PlayerMode::Absent
			},
			flagged: view.flagged,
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
			// pzr:dev D213 a view whose lighting is switched off (a harness window that follows the scene's switch) draws no vision polygon either, so it equals the scene's picture, where both are off
			debug_options: std::collections::BTreeMap::from([
				(DEBUG_NO_LIGHTING.to_owned(), view.lighting.is_off()),
				(DEBUG_VISION_POLYGON.to_owned(), !view.lighting.is_off()),
			]),
			climate: std::collections::BTreeMap::new(),
			climate_flags: Default::default(),
			snow_target: None,
			live_weather: None,
			global_light: None,
			switch_states: Default::default(),
			rooms_start_dark: false,
			stock_vertices: Default::default(),
			scene_keys: Map::new(),
			view_centre: view.character_place.map(|_| (view.camera.x, view.camera.y)),
			character_height: view
				.character_place
				.map_or(0.0, |place| place.level - place.level.floor()),
			scene_place: (place.x - square_x, place.y - square_y),
		}
	}

	/// How the scene draws the character (scene key `character`): every shot of such a scene, those with the player hidden too, is drawn through the
	/// canvas path, so that a frame with the character and one without differ by the character only.
	pub fn character_drawing(&self) -> Option<CharacterDrawing> {
		match self.scene_keys.get("character").and_then(Value::as_str) {
			Some("body") => Some(CharacterDrawing::Body),
			Some("capsule") => Some(CharacterDrawing::Capsule),
			_ => None,
		}
	}

	/// Whether the scene draws its `zombie` objects as bodies (scene key `zombies`: `body`): each stands at its place in the canvas path's window
	/// pass, dressed by the look files the offscreen tool is given, in the idle pose.
	pub fn zombies_drawn(&self) -> bool {
		self.scene_keys.get("zombies").and_then(Value::as_str) == Some("body")
	}

	/// Whether the character is in this shot's picture: its scene draws one and the player is visible.
	pub fn character_is_shown(&self) -> bool {
		self.character_drawing().is_some() && self.settings.player == PlayerMode::Visible
	}

	/// Whether the scene has the hidden player turn through north, east, south and west before the picture (scene key `look_around`, the frames
	/// of each turn): the squares he looked at on the way stay seen.
	pub fn looks_around(&self) -> bool {
		self.scene_keys
			.get("look_around")
			.and_then(Value::as_f64)
			.is_some_and(|frames| frames > 0.0)
	}

	/// Whether the vision polygon is drawn: the debug option's default holds unless the scene switches it off (`vision-darkening.md` VD7, VD13).
	pub fn vision_polygon_is_on(&self) -> bool {
		self.debug_options.get(DEBUG_VISION_POLYGON) != Some(&false)
	}

	/// Whether the scene switched lighting off.
	pub fn lighting_is_off(&self) -> bool {
		self.debug_options.get(DEBUG_NO_LIGHTING) == Some(&true)
	}

	/// The scene as resolved for this shot (sidecar key `scene`): the file's own keys, the defaults filled in, the
	/// phase's replacements of `zoom` and `player` (not of `ox` and `oy`, as the stock sidecar), then `name`,
	/// `resolution` and `shot_name`.
	pub fn resolved_scene(
		&self,
		resolution: &str,
	) -> Value {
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
		let shots = SceneFile::parse(r#"{"x": 1, "y": 2}"#, "plain").unwrap().shots();
		assert_eq!(shots.len(), 1);
		assert_eq!(shots[0].shot_name, "plain");
		assert!(shots[0].phase.is_none());
	}

	#[test]
	fn a_scene_with_one_phase_is_named_like_a_scene_without() {
		let shots = SceneFile::parse(r#"{"phases": [{"name": "lit"}]}"#, "r").unwrap().shots();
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
			(shots[1].settings.zoom, shots[1].settings.ox, shots[1].settings.oy),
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
		assert_eq!(scene["ox"], 0.5, "a phase's ox is in the camera numbers, not in the scene");
		assert_eq!(scene["facing"], "S");
		assert_eq!(scene["shot_name"], "r__wide");
		assert_eq!(scene["resolution"], "1280x720");
	}

	#[test]
	fn a_scene_draws_its_zombies_as_bodies_only_when_it_says_so() {
		let drawn = SceneFile::parse(r#"{"zombies": "body", "phases": [{"name": "a"}]}"#, "z").unwrap().shots();
		assert!(drawn[0].zombies_drawn());
		let plain = SceneFile::parse(r#"{"phases": [{"name": "a"}]}"#, "z").unwrap().shots();
		assert!(!plain[0].zombies_drawn());
	}

	#[test]
	fn a_scene_that_names_a_character_draws_it_in_every_shot_and_shows_it_where_the_player_is_visible()
	 {
		let text = r#"{"character": "body", "phases": [{"name": "hid", "player": "hidden"}, {"name": "vis", "player": "visible"}]}"#;
		let shots = SceneFile::parse(text, "c").unwrap().shots();
		assert_eq!(shots[0].character_drawing(), Some(CharacterDrawing::Body));
		assert_eq!(shots[1].character_drawing(), Some(CharacterDrawing::Body));
		assert!(!shots[0].character_is_shown());
		assert!(shots[1].character_is_shown());
		let plain = SceneFile::parse(r#"{"player": "visible"}"#, "p").unwrap().shots();
		assert_eq!(plain[0].character_drawing(), None);
		assert!(!plain[0].character_is_shown());
	}
}
