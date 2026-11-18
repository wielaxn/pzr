//! The input state of the client's VM: the host's devices, what the frame sampled from them, the key binding table and the text box that has the
//! keyboard (spec/ui/input.md).

use std::cell::{Cell, RefCell};

use pz_input::{CharacterBindings, JoypadSnapshot};
use pz_ui::{ElementId, HostInput, KeyBindings, KeyboardState, MouseState, TextEntryEvent};

/// How many controller slots the engine has, whether or not a controller is plugged in (spec/ui/joypad.md J1).
pub const CONTROLLER_SLOTS: usize = 16;
/// What the controller functions answer for an empty slot's GUID and name (J1; measured at the menu).
pub const EMPTY_SLOT_TEXT: &str = "???";

/// One controller slot: what the host reported about the device in it and its state at this frame's snapshot.
#[derive(Clone, Debug, Default)]
pub struct JoypadSlot {
	pub guid: String,
	pub name: String,
	pub snapshot: JoypadSnapshot,
}

/// How many local players share the screen until a game says otherwise (spec/ui/input.md I31).
pub const DEFAULT_ACTIVE_PLAYERS: usize = 1;

/// Everything the frame's input step and the Lua's input calls share.
pub struct InputState {
	/// What the host's devices have done since the last frame.
	pub host: RefCell<HostInput>,
	/// The mouse as the frame sampled it.
	pub mouse: RefCell<MouseState>,
	/// The keyboard as the frame sampled it.
	pub keyboard: RefCell<KeyboardState>,
	/// The table of key bindings the Lua fills (`addKeyBinding`).
	pub bindings: RefCell<KeyBindings>,
	/// The key presses and typed characters the frame sampled, for the text box that has the keyboard.
	pub text_queue: RefCell<Vec<TextEntryEvent>>,
	/// The text box that is the global active text entry: the newest one made, or the one that took focus (spec/ui/input.md I23).
	pub active_text_entry: Cell<Option<ElementId>>,
	/// The text cut or copied in a text box.
	pub clipboard: RefCell<String>,
	/// The engine's one modal dialog slot (I20).
	pub modal: Cell<Option<ElementId>>,
	/// The pointer-visible flag the game and the Lua set (`Mouse.setCursorVisible`, spec/ui/windows-and-widgets.md W6).
	pub cursor_visible: Cell<bool>,
	/// Whether the pointer is confined to the window and drawn by the engine (the option `lockCursorToWindow`, V11).
	pub lock_cursor: Cell<bool>,
	/// How many local players the screen is split between.
	pub active_players: Cell<usize>,
	/// Whether the game has a first local player: the world events that need one wait for it (I14).
	pub first_player_exists: Cell<bool>,
	/// Whether an interface element took the last turn of the wheel (a pane that scrolls by it, a menu): the camera does not zoom by that turn.
	pub wheel_taken: Cell<bool>,
	/// Whether the pointer is over any visible interface element, whether or not the element took the wheel.
	pub pointer_over_interface: Cell<bool>,
	/// The 16 controller slots, as the host last reported them.
	pub joypads: RefCell<Vec<JoypadSlot>>,
	/// The controller bindings of the game's controls (spec/ui/joypad.md J20).
	pub character_bindings: RefCell<CharacterBindings>,
	/// The stick each of the two stick bindings (`Movement`, `Aiming`) uses now, as a position in `JoypadAxis2d`; `None` when cleared.
	pub stick_bindings: RefCell<[Option<usize>; 2]>,
}

/// The sticks the two stick bindings use until the Lua changes them: the left stick moves, the right stick aims (J20).
pub const DEFAULT_STICK_BINDINGS: [Option<usize>; 2] = [Some(0), Some(1)];

impl Default for InputState {
	fn default() -> Self {
		InputState {
			host: RefCell::default(),
			mouse: RefCell::default(),
			keyboard: RefCell::default(),
			bindings: RefCell::default(),
			text_queue: RefCell::default(),
			active_text_entry: Cell::new(None),
			clipboard: RefCell::default(),
			modal: Cell::new(None),
			cursor_visible: Cell::new(true),
			lock_cursor: Cell::new(false),
			active_players: Cell::new(DEFAULT_ACTIVE_PLAYERS),
			first_player_exists: Cell::new(false),
			wheel_taken: Cell::new(false),
			pointer_over_interface: Cell::new(false),
			joypads: RefCell::new(vec![JoypadSlot::default(); CONTROLLER_SLOTS]),
			character_bindings: RefCell::default(),
			stick_bindings: RefCell::new(DEFAULT_STICK_BINDINGS),
		}
	}
}
