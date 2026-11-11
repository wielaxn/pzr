//! The input plugin, derived from the owner's input plugin (`input/core`): raw input events become the state of named actions.
//!
//! - [`types`]: plain data: [`DeviceId`], [`PhysicalKey`], [`Action`], [`RawInputEvent`], [`ActionData`] and the binding records.
//! - [`logic`]: the rules that need no scheduler: the [`logic::input_map`] binding functions and the [`logic::action_state`] queries.
//! - [`ecs`]: [`InputPlugin`], its resources and the systems of the frame's Input stage.
//!
//! What a pz consumer reads each frame: the [`ResourceActionState`] for keys and buttons, the [`ResourceMouseState`] for the pointer,
//! the wheel and drags, and the [`ResourceTextInput`] for typed text. A backend (the window plugin) fills [`ResourceRawInput`],
//! [`ResourceTextInput`] and the [`ResourceInputClock`].

pub mod ecs;
pub mod logic;
pub mod types;

pub use ecs::plugin::InputPlugin;
pub use ecs::resources::action_state::{ActionStateEntry, ResourceActionState};
pub use ecs::resources::clock::ResourceInputClock;
pub use ecs::resources::input_map::ResourceInputMap;
pub use ecs::resources::mouse_state::ResourceMouseState;
pub use ecs::resources::raw_input::ResourceRawInput;
pub use ecs::resources::text_input::ResourceTextInput;
pub use ecs::resources::timing_config::ResourceInputTimingConfig;
pub use ecs::resources::tracking_state::{PhysicalInputTimingState, ResourceInputTrackingState};
pub use logic::api::{ActionConsumer, ActionQuery, InputBindings};
pub use logic::joypad_bindings::{
	AXES_1D, AXES_2D, BUTTONS, CharacterBindings, JoypadInput, control_defaults,
};
pub use logic::joypad_values::{
	AIMING_STICK, JoypadSnapshot, MOVEMENT_STICK, StickConfig, dpad_from_hat, stick_is_applied,
	stick_values, trigger_value,
};
pub use logic::key_names::{
	display_name_of, key_names_text, key_row_from_name, physical_key_from_name,
};
pub use logic::key_table::KEY_TABLE;
pub use logic::modified_key::input_map_bind_modified_key;
pub use logic::sdl_scancodes::{physical_key_of_sdl_scancode, sdl_scancode_of};
pub use logic::stock_key_codes::{UNBOUND_CODE, key_row_of_stock_code, stock_key_code};
pub use types::action::{Action, ActionDevice, ActionEnum, IntoAction};
pub use types::action_data::{ActionData, HighestValueResult};
pub use types::device::{DEVICE_ID_KEYBOARD, DEVICE_ID_MOUSE, DeviceId};
pub use types::key_row::KeyRow;
pub use types::mapping::{
	AxisPairBindOptions, AxisPairBinding, ChordMapping, MappingDetails, MappingTimingOverride,
	TapHoldOpts,
};
pub use types::modifier_set::ModifierSet;
pub use types::physical_key::{Chord, PhysicalKey};
pub use types::raw_event::RawInputEvent;
pub use types::stock_key_code::StockKeyCode;
pub use types::tracker::PhysicalInputTrackerKey;
