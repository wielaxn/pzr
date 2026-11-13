//! The music instance's global parameters: the eight the game keeps for it, the state names the screens use, and the rule that a value is sent
//! only when it changes (spec/audio/ui.md UA4, UA5, UA6).

/// The event the one music instance plays: the sound script `MusicCombined`, started once per session.
pub const MUSIC_EVENT: &str = "event:/Music/Main";

/// The eight global parameters set to 0 when the music starts, in the order of the measured start-up (spec/audio/ui.md UA4).
pub const MUSIC_PARAMETERS: [&str; 8] = [
	"MusicActionStyle",
	"MusicIntensity",
	"MusicThreat",
	"MusicState",
	"MusicToggleMute",
	"MusicWakeState",
	"MusicZombiesTargeting",
	"MusicZombiesVisible",
];

/// The parameter the screens move.
pub const MUSIC_STATE_PARAMETER: &str = "MusicState";

/// The parameter the options screen's "music action style" sets.
pub const MUSIC_ACTION_STYLE_PARAMETER: &str = "MusicActionStyle";

/// The name of the marker the title screen's lightning follows (spec/audio/ui.md UA6).
pub const LIGHTNING_MARKER: &str = "Lightning";

/// Which screen the music follows (`setMusicState`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MusicState {
	/// The main menu.
	MainMenu,
	/// The loading screen.
	Loading,
	/// The game.
	InGame,
	/// The pause menu, and a paused game.
	PauseMenu,
	/// The tutorial.
	Tutorial,
}

impl MusicState {
	/// The state a script's name stands for (spec/audio/ui.md UA5); none for another name.
	pub fn from_name(name: &str) -> Option<MusicState> {
		match name {
			"MainMenu" => Some(MusicState::MainMenu),
			"Loading" => Some(MusicState::Loading),
			"InGame" => Some(MusicState::InGame),
			"PauseMenu" => Some(MusicState::PauseMenu),
			"Tutorial" => Some(MusicState::Tutorial),
			_ => None,
		}
	}

	/// The parameter value of the state: 0 menu, 1 loading, 2 game, 3 paused, 4 tutorial.
	pub fn value(self) -> f32 {
		match self {
			MusicState::MainMenu => 0.0,
			MusicState::Loading => 1.0,
			MusicState::InGame => 2.0,
			MusicState::PauseMenu => 3.0,
			MusicState::Tutorial => 4.0,
		}
	}
}

/// The value of `MusicActionStyle` for the option's two choices (1 or 2 give 0 or 1); none for another number.
pub fn action_style_value(option: i64) -> Option<f32> {
	match option {
		1 => Some(0.0),
		2 => Some(1.0),
		_ => None,
	}
}

/// What the program last told the music's parameters: a value is sent only when it differs.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct MusicParameters {
	values: [f32; 8],
}

impl MusicParameters {
	/// All eight at 0, as the music starts.
	pub fn new() -> MusicParameters {
		MusicParameters::default()
	}

	/// Notes a new value; true when it differs from the last one (and so must be sent). A name that is not one of the eight is never sent.
	pub fn set(
		&mut self,
		name: &str,
		value: f32,
	) -> bool {
		let Some(index) = MUSIC_PARAMETERS.iter().position(|known| *known == name) else {
			return false;
		};
		let changed = self.values[index] != value;
		self.values[index] = value;
		changed
	}

	/// The last value of a parameter.
	pub fn get(
		&self,
		name: &str,
	) -> Option<f32> {
		MUSIC_PARAMETERS.iter().position(|known| *known == name).map(|index| self.values[index])
	}
}

/// A timeline marker the music event passed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MusicMarker {
	/// The marker's name (`ReStart`, `Lightning`, `Break`).
	pub name: String,
	/// Where in the event's timeline it is, in milliseconds.
	pub position_ms: i32,
}

impl MusicMarker {
	/// Whether this is the marker the title screen's lightning follows.
	pub fn is_lightning(&self) -> bool {
		self.name == LIGHTNING_MARKER
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn the_five_state_names_map_to_zero_through_four() {
		let values: Vec<f32> = ["MainMenu", "Loading", "InGame", "PauseMenu", "Tutorial"]
			.iter()
			.map(|name| MusicState::from_name(name).expect("a state").value())
			.collect();
		assert_eq!(values, [0.0, 1.0, 2.0, 3.0, 4.0]);
		assert_eq!(MusicState::from_name("Other"), None);
	}

	#[test]
	fn the_option_choices_one_and_two_give_the_style_zero_and_one() {
		assert_eq!(action_style_value(1), Some(0.0));
		assert_eq!(action_style_value(2), Some(1.0));
		assert_eq!(action_style_value(3), None);
	}

	#[test]
	fn a_value_is_sent_only_when_it_changes_and_the_start_value_is_zero() {
		let mut parameters = MusicParameters::new();
		assert!(!parameters.set("MusicState", 0.0));
		assert!(parameters.set("MusicState", 1.0));
		assert!(!parameters.set("MusicState", 1.0));
		assert!(parameters.set("MusicState", 0.0));
		assert!(!parameters.set("MusicLibrary", 1.0), "the library is never sent");
		assert_eq!(parameters.get("MusicState"), Some(0.0));
	}
}
