//! The binding and query surface for game code: actions named by enum values, with the functions of [`super::input_map`] and
//! [`super::action_state`] behind them (the owner's `WorldSubInput`, as three small views over the resources).

use pz_entities::hecs::Entity;

use crate::ecs::resources::action_state::ResourceActionState;
use crate::ecs::resources::input_map::ResourceInputMap;
use crate::logic::action_state::*;
use crate::logic::input_map::*;
use crate::logic::modified_key::input_map_bind_modified_key;
use crate::types::action::IntoAction;
use crate::types::device::DeviceId;
use crate::types::mapping::{AxisPairBindOptions, TapHoldOpts};
use crate::types::modifier_set::ModifierSet;
use crate::types::physical_key::{Chord, PhysicalKey};

/// Adds bindings to the input map.
pub struct InputBindings<'a> {
	pub input_map: &'a mut ResourceInputMap,
}

impl InputBindings<'_> {
	/// Binds a single physical key to an action.
	pub fn bind_button(
		&mut self,
		action: impl IntoAction,
		key: PhysicalKey,
	) {
		input_map_bind_button(self.input_map, action.into_action(), key);
	}

	/// Binds keys that must be held together; one key is a plain button.
	pub fn bind_chord(
		&mut self,
		action: impl IntoAction,
		chord: &Chord,
	) {
		input_map_bind_chord(self.input_map, action.into_action(), chord);
	}

	/// Binds a key that counts only while the modifier keys are held (either side of each); no modifier is a plain button.
	pub fn bind_modified_key(
		&mut self,
		action: impl IntoAction,
		modifiers: ModifierSet,
		key: PhysicalKey,
	) {
		input_map_bind_modified_key(self.input_map, action.into_action(), modifiers, key);
	}

	/// Binds a single physical axis (mouse motion, trigger, stick) to an action.
	pub fn bind_axis(
		&mut self,
		action: impl IntoAction,
		key: PhysicalKey,
	) {
		input_map_bind_axis_single(self.input_map, action.into_action(), key);
	}

	/// Binds several inputs to one two-axis action (movement, for one).
	pub fn bind_axis_pair(
		&mut self,
		action: impl IntoAction,
		options: &AxisPairBindOptions,
	) {
		input_map_bind_axis_pair(self.input_map, action.into_action(), options);
	}

	/// Binds a quick press and release.
	pub fn bind_tap(
		&mut self,
		action: impl IntoAction,
		key: PhysicalKey,
		options: &TapHoldOpts,
	) {
		input_map_bind_tap(self.input_map, action.into_action(), key, options);
	}

	/// Binds a sustained press.
	pub fn bind_hold(
		&mut self,
		action: impl IntoAction,
		key: PhysicalKey,
		options: &TapHoldOpts,
	) {
		input_map_bind_hold(self.input_map, action.into_action(), key, options);
	}

	/// Binds two taps in a row.
	pub fn bind_double_tap(
		&mut self,
		action: impl IntoAction,
		key: PhysicalKey,
		options: &TapHoldOpts,
	) {
		input_map_bind_double_tap(self.input_map, action.into_action(), key, options);
	}

	/// Removes every binding.
	pub fn clear_mappings(&mut self) {
		input_map_clear(self.input_map);
	}
}

/// Asks about the state of actions.
pub struct ActionQuery<'a> {
	pub state: &'a ResourceActionState,
}

impl ActionQuery<'_> {
	pub fn is_pressed(
		&self,
		action: impl IntoAction,
		device: DeviceId,
	) -> bool {
		action_state_pressed(self.state, action.into_action(), device)
	}

	/// Whether the action became active this frame; with `include_latched`, also earlier in the frame being collected.
	pub fn is_just_pressed(
		&self,
		action: impl IntoAction,
		device: DeviceId,
		include_latched: bool,
	) -> bool {
		action_state_just_pressed(self.state, action.into_action(), device, include_latched)
	}

	pub fn is_just_released(
		&self,
		action: impl IntoAction,
		device: DeviceId,
		include_latched: bool,
	) -> bool {
		action_state_just_released(self.state, action.into_action(), device, include_latched)
	}

	pub fn get_value(
		&self,
		action: impl IntoAction,
		device: DeviceId,
	) -> f32 {
		action_state_value(self.state, action.into_action(), device)
	}

	/// The window entity that received the input behind the action.
	pub fn get_window(
		&self,
		action: impl IntoAction,
		device: DeviceId,
	) -> Option<Entity> {
		action_state_window(self.state, action.into_action(), device)
	}

	/// When the action last changed, in milliseconds of the input clock.
	pub fn get_timestamp(
		&self,
		action: impl IntoAction,
		device: DeviceId,
	) -> f64 {
		action_state_get_data(self.state, action.into_action(), device)
			.map_or(0.0, |data| data.timestamp)
	}

	pub fn get_axis_pair(
		&self,
		action: impl IntoAction,
		device: DeviceId,
	) -> Option<[f32; 2]> {
		action_state_axis_pair(self.state, action.into_action(), device)
	}

	pub fn is_just_tapped(
		&self,
		action: impl IntoAction,
		device: DeviceId,
	) -> bool {
		action_state_just_tapped(self.state, action.into_action(), device)
	}

	pub fn is_just_double_tapped(
		&self,
		action: impl IntoAction,
		device: DeviceId,
	) -> bool {
		action_state_just_double_tapped(self.state, action.into_action(), device)
	}

	pub fn is_holding(
		&self,
		action: impl IntoAction,
		device: DeviceId,
	) -> bool {
		action_state_is_holding(self.state, action.into_action(), device)
	}

	pub fn just_started_holding(
		&self,
		action: impl IntoAction,
		device: DeviceId,
	) -> bool {
		action_state_just_started_holding(self.state, action.into_action(), device)
	}

	pub fn just_stopped_holding(
		&self,
		action: impl IntoAction,
		device: DeviceId,
	) -> bool {
		action_state_just_stopped_holding(self.state, action.into_action(), device)
	}
}

/// Takes events off the action state so that each is seen once, however many frames pass before gameplay looks.
pub struct ActionConsumer<'a> {
	pub state: &'a mut ResourceActionState,
}

macro_rules! consumer_methods {
	($($one:ident => $one_fn:ident, $any:ident => $any_fn:ident;)*) => {
		impl ActionConsumer<'_> {
			$(
				pub fn $one(&mut self, action: impl IntoAction, device: DeviceId) -> bool {
					$one_fn(self.state, action.into_action(), device)
				}

				pub fn $any(&mut self, action: impl IntoAction) -> bool {
					$any_fn(self.state, action.into_action())
				}
			)*
		}
	};
}

consumer_methods! {
	consume_just_pressed => action_state_consume_just_pressed,
	consume_any_just_pressed => action_state_consume_any_just_pressed;
	consume_just_released => action_state_consume_just_released,
	consume_any_just_released => action_state_consume_any_just_released;
	consume_just_tapped => action_state_consume_just_tapped,
	consume_any_just_tapped => action_state_consume_any_just_tapped;
	consume_just_double_tapped => action_state_consume_just_double_tapped,
	consume_any_just_double_tapped => action_state_consume_any_just_double_tapped;
	consume_just_started_holding => action_state_consume_just_started_holding,
	consume_any_just_started_holding => action_state_consume_any_just_started_holding;
	consume_just_stopped_holding => action_state_consume_just_stopped_holding,
	consume_any_just_stopped_holding => action_state_consume_any_just_stopped_holding;
}
