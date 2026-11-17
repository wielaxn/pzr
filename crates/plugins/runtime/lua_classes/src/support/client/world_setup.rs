//! What the Lua sets before it starts a solo game (spec/ui/boot-and-flow.md B10): the game mode, the name of the world, the map, the sandbox preset, the
//! description of the survivor with its traits, and where the player starts.

use pz_lua::Value;

/// The game mode text of a client at its menu (spec/ui/boot-and-flow.md B10, measured: `getCore():getGameMode()` is `Sandbox` there).
pub const MENU_GAME_MODE: &str = "Sandbox";

/// The game mode the tutorial's start sets.
pub const TUTORIAL_GAME_MODE: &str = "Tutorial";

/// The setup of the game being started.
#[derive(Clone, Debug, Default)]
pub struct WorldSetup {
	/// The game mode the Lua named (`getWorld():setGameMode`): `Apocalypse`, `Sandbox`, `Challenge`, `Tutorial`...
	pub game_mode: Option<String>,
	/// The world's name, which is the name of its save folder.
	pub world_name: Option<String>,
	/// The map folders, joined with `;`.
	pub map: Option<String>,
	/// The sandbox preset name.
	pub preset: Option<String>,
	/// The survivor description the creation screens filled.
	pub player_description: Option<Value>,
	/// The traits the creation screens chose, as the Lua values they were added as.
	pub traits: Vec<Value>,
	/// The start position of the player (`setLuaPosX`, `Y`, `Z`).
	pub position: [f32; 3],
	/// The spawn region the player chose (`setSpawnRegion`).
	pub spawn_region: Option<String>,
	/// The cell of the spawn (`setLuaSpawnCellX`, `Y`).
	pub spawn_cell: [i32; 2],
}

impl WorldSetup {
	/// The world map setting: the Lua's choice, else the default setting.
	pub fn map_setting(&self) -> &str {
		self.map.as_deref().unwrap_or(super::map_folders::DEFAULT_MAP)
	}

	/// Whether the screens asked for the tutorial.
	pub fn is_tutorial(&self) -> bool {
		self.game_mode_text() == TUTORIAL_GAME_MODE
	}

	/// The game mode `getCore():getGameMode()` answers: the one set for the game, else the menu's.
	pub fn game_mode_text(&self) -> &str {
		self.game_mode.as_deref().unwrap_or(MENU_GAME_MODE)
	}
}
