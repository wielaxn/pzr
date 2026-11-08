//! Logical game actions: an enum value resolved to a 64-bit number, so two enums with equal numbers never collide.

use std::any::TypeId;
use std::sync::Mutex;

use crate::types::device::DeviceId;

/// A logical game action as the input plugin knows it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Action(pub u64);

/// An enum whose values are actions. The number is the value's place in the enum.
pub trait ActionEnum: Copy + 'static {
	fn number(self) -> u32;
}

/// Implements [`ActionEnum`] for a plain enum, taking each value's number from its place.
#[macro_export]
macro_rules! action_enum {
	($enum_type:ty) => {
		impl $crate::ActionEnum for $enum_type {
			fn number(self) -> u32 {
				self as u32
			}
		}
	};
}

/// Anything a binding or a query can name an action by: an [`ActionEnum`] value or an [`Action`].
pub trait IntoAction {
	fn into_action(self) -> Action;
}

impl IntoAction for Action {
	fn into_action(self) -> Action {
		self
	}
}

impl<E: ActionEnum> IntoAction for E {
	fn into_action(self) -> Action {
		Action::of(self)
	}
}

/// The enum types that have been used as actions, in the order they were first used: a type's place is its id.
static ACTION_TYPES: Mutex<Vec<TypeId>> = Mutex::new(Vec::new());

impl Action {
	/// The globally unique action of an enum value: the enum type's id in the upper half, the value's number in the lower.
	pub fn of<E: ActionEnum>(value: E) -> Action {
		let type_id = enum_type_id::<E>();
		Action((u64::from(type_id) << 32) | u64::from(value.number()))
	}
}

fn enum_type_id<E: ActionEnum>() -> u32 {
	let wanted = TypeId::of::<E>();
	let mut seen = ACTION_TYPES.lock().expect("the action type list is never poisoned");
	let place = match seen.iter().position(|known| *known == wanted) {
		Some(place) => place,
		None => {
			seen.push(wanted);
			seen.len() - 1
		}
	};
	u32::try_from(place).expect("fewer than four billion action enums")
}

/// One action on one device.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ActionDevice {
	pub action: Action,
	pub device_id: DeviceId,
}
