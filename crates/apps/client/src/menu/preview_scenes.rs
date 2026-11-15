//! The model previews of the interface as scenes the 3D pass draws: for each preview element the frame draws, who it shows (the creation
//! screens' description, or a character of the game), how that one is dressed, which way it faces and the animation it plays
//! (spec/render/animation-api.md AP15, spec/ui/drawing.md D38).

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use pz_lua_api::{CharacterDress, LuaHost, ModelPreviewState};
use pz_render_shared::character_model::{BodySex, CharacterLook};
use pz_render_shared::types::preview_scene::{PreviewAnimation, PreviewFraming, PreviewScene};
use pz_render_ui::{DrawItem, ElementId, UiFrame, model_element};

use crate::play::character_look::CharacterDresser;

/// The compass names and the way each faces, east 0 and south a quarter turn: seen from the south, south faces the viewer.
const DIRECTION_ANGLES: [(&str, f32); 8] = [
	("E", 0.0),
	("SE", std::f32::consts::FRAC_PI_4),
	("S", std::f32::consts::FRAC_PI_2),
	("SW", 3.0 * std::f32::consts::FRAC_PI_4),
	("W", std::f32::consts::PI),
	("NW", 5.0 * std::f32::consts::FRAC_PI_4),
	("N", 3.0 * std::f32::consts::FRAC_PI_2),
	("NE", 7.0 * std::f32::consts::FRAC_PI_4),
];
/// The animation set of the previews and the state a preview that was never told one is in (the action group's initial state).
const AVATAR_SET_FOLDER: &str = "media/AnimSets/player-avatar";
const INITIAL_STATE: &str = "idle";
/// The folder of the install the clips are in, under `media/anims_X`, and the part of a clip's name before the first underscore that names it.
const CLIP_FOLDER_SEPARATOR: char = '_';

/// A state's animation: the clip and the speed it plays at.
#[derive(Clone, Debug, PartialEq)]
struct StateAnimation {
	clip: String,
	speed: f32,
}

/// Makes the scenes of the previews of a frame and keeps what they cost to make: the dresser, the looks made, the animation of each state.
pub struct PreviewScenes {
	install: PathBuf,
	dresser: Option<Option<CharacterDresser>>,
	/// The look last made for each preview, with the dress it was made from: a preview whose dress did not change keeps its look (and so its models).
	looks: HashMap<ElementId, (CharacterDress, Arc<CharacterLook>)>,
	animations: HashMap<String, Option<StateAnimation>>,
}

impl PreviewScenes {
	pub fn new(install: &Path) -> PreviewScenes {
		PreviewScenes {
			install: install.to_path_buf(),
			dresser: None,
			looks: HashMap::new(),
			animations: HashMap::new(),
		}
	}

	/// The install the scenes read from.
	pub fn install(&self) -> &Path {
		&self.install
	}

	/// The scene of each model preview `frame` draws, `now_ms` into the run.
	pub fn scenes_of(
		&mut self,
		host: &LuaHost,
		frame: &UiFrame,
		now_ms: f64,
	) -> Vec<(ElementId, PreviewScene)> {
		let mut scenes = Vec::new();
		for item in &frame.items {
			let DrawItem::Quad(quad) = item else {
				continue;
			};
			let Some(element) = quad.picture.and_then(model_element) else {
				continue;
			};
			if scenes.iter().any(|(seen, _)| *seen == element) {
				continue;
			}
			let state = host.model_preview(element);
			if let Some(scene) = state.and_then(|state| self.scene(host, element, &state, now_ms)) {
				scenes.push((element, scene));
			}
		}
		scenes
	}

	fn scene(
		&mut self,
		host: &LuaHost,
		element: ElementId,
		state: &ModelPreviewState,
		now_ms: f64,
	) -> Option<PreviewScene> {
		let dress = host.preview_dress(&state.subject)?;
		let sex = if dress.female {
			BodySex::Female
		} else {
			BodySex::Male
		};
		let look = self.look_of(host, element, dress);
		Some(PreviewScene {
			look,
			sex,
			angle: direction_angle(&state.direction),
			animation: self.animation_of(state, now_ms),
			framing: PreviewFraming {
				zoom: state.zoom,
				x_offset: state.x_offset,
				y_offset: state.has_y_offset.then_some(state.y_offset),
				isometric: state.isometric,
			},
		})
	}

	/// The look of the dress, made again only when the dress changed; the plain body when the install's files cannot make one.
	fn look_of(
		&mut self,
		host: &LuaHost,
		element: ElementId,
		dress: CharacterDress,
	) -> Option<Arc<CharacterLook>> {
		if let Some((made_from, look)) = self.looks.get(&element)
			&& *made_from == dress
		{
			return Some(look.clone());
		}
		let install = self.install.clone();
		let dresser = self.dresser.get_or_insert_with(|| {
			CharacterDresser::new(host, &install)
				.map_err(|why| eprintln!("WARNING: preview look: {why}"))
				.ok()
		});
		let made = dresser.as_mut()?.look(&dress);
		match made {
			Ok(made) => {
				self.looks.insert(element, (dress, made.look.clone()));
				Some(made.look)
			}
			Err(why) => {
				eprintln!("WARNING: preview look: {why}");
				None
			}
		}
	}

	/// The animation the preview plays: its state's clip, as far in as the time and the state's speed say; still at the first instant unless the Lua
	/// set the preview to animate.
	fn animation_of(
		&mut self,
		state: &ModelPreviewState,
		now_ms: f64,
	) -> Option<PreviewAnimation> {
		let name = if state.animation_state.is_empty() {
			INITIAL_STATE
		} else {
			state.animation_state.as_str()
		};
		let install = &self.install;
		let animation = self
			.animations
			.entry(name.to_owned())
			.or_insert_with(|| state_animation(install, name))
			.clone()?;
		let seconds = if state.animate {
			(now_ms / 1000.0) as f32 * animation.speed
		} else {
			0.0
		};
		Some(PreviewAnimation {
			clip: animation.clip,
			seconds,
		})
	}
}

/// The way the compass direction `name` faces; south, which faces the viewer, for a name that is none.
fn direction_angle(name: &str) -> f32 {
	DIRECTION_ANGLES
		.iter()
		.find(|(candidate, _)| *candidate == name)
		.map_or(std::f32::consts::FRAC_PI_2, |(_, angle)| *angle)
}

/// The clip and speed of the avatar animation set's node for a state, read from the install's node file (`AnimSets/player-avatar/<state>/*.xml`).
fn state_animation(
	install: &Path,
	state: &str,
) -> Option<StateAnimation> {
	let folder = install.join(AVATAR_SET_FOLDER).join(state);
	let file = std::fs::read_dir(folder)
		.ok()?
		.filter_map(Result::ok)
		.find(|entry| entry.path().extension().is_some_and(|extension| extension == "xml"))?;
	let text = std::fs::read_to_string(file.path()).ok()?;
	let name = tag_text(&text, "m_AnimName")?;
	let speed = tag_text(&text, "m_SpeedScale").and_then(|text| text.parse().ok()).unwrap_or(1.0);
	let group = name.split(CLIP_FOLDER_SEPARATOR).next()?;
	Some(StateAnimation {
		clip: format!("{group}/{name}"),
		speed,
	})
}

/// The text of the first element `tag` of a small XML file.
fn tag_text<'a>(
	text: &'a str,
	tag: &str,
) -> Option<&'a str> {
	let start = text.find(&format!("<{tag}>"))? + tag.len() + 2;
	let end = start + text[start..].find(&format!("</{tag}>"))?;
	Some(text[start..end].trim())
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn the_eight_directions_are_eighths_of_a_turn_and_south_faces_the_viewer() {
		assert_eq!(direction_angle("S"), std::f32::consts::FRAC_PI_2);
		assert_eq!(direction_angle("E"), 0.0);
		assert_eq!(direction_angle("anything else"), std::f32::consts::FRAC_PI_2);
		let eighth = std::f32::consts::FRAC_PI_4;
		assert!((direction_angle("SE") - eighth).abs() < 1e-6);
	}

	#[test]
	fn a_node_file_gives_its_clip_and_speed() {
		let text = "<animNode>\n\t<m_Name>Idle</m_Name>\n\t<m_AnimName>Bob_Idle</m_AnimName>\n\t<m_SpeedScale>0.24</m_SpeedScale>\n</animNode>";
		assert_eq!(tag_text(text, "m_AnimName"), Some("Bob_Idle"));
		assert_eq!(tag_text(text, "m_SpeedScale"), Some("0.24"));
		assert_eq!(tag_text(text, "m_Missing"), None);
	}
}
