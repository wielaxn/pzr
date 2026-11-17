//! The key binding table: names of actions to the keys that do them (spec/ui/input.md I28, I29).

use super::key_codes::{ALT_KEYS, CONTROL_KEYS, SHIFT_KEYS};
use super::mouse_state::MOUSE_KEY_BASE;

/// The name the engine answers a lookup of an unknown action with (I28).
pub const EMPTY_BINDING_NAME: &str = "empty";

/// One action's keys: the primary and the alternate code (0 for none) and the modifiers it needs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeyBinding {
	pub name: String,
	pub key: i32,
	pub alt_key: i32,
	pub shift: bool,
	pub ctrl: bool,
	pub alt: bool,
}

impl KeyBinding {
	/// The binding a lookup of a missing name gives: no keys and no modifiers.
	pub fn empty() -> KeyBinding {
		KeyBinding {
			name: EMPTY_BINDING_NAME.to_owned(),
			key: 0,
			alt_key: 0,
			shift: false,
			ctrl: false,
			alt: false,
		}
	}

	fn modifiers(&self) -> [bool; 3] {
		[self.shift, self.ctrl, self.alt]
	}
}

/// Which modifier keys are held and which mouse buttons count as down: what the validity of a binding is judged against.
pub struct HeldKeys<'a> {
	pub shift: bool,
	pub ctrl: bool,
	pub alt: bool,
	/// Whether a mouse button code (10000 and up) is down by the interface-checked state.
	pub mouse_down: &'a dyn Fn(i32) -> bool,
}

impl HeldKeys<'_> {
	fn modifiers(&self) -> [bool; 3] {
		[self.shift, self.ctrl, self.alt]
	}
}

/// The table of bindings in the order they were added.
#[derive(Clone, Debug, Default)]
pub struct KeyBindings {
	list: Vec<KeyBinding>,
}

impl KeyBindings {
	/// Stores a binding, replacing the earlier one of the same name.
	pub fn add(
		&mut self,
		binding: KeyBinding,
	) {
		match self.list.iter_mut().find(|own| own.name == binding.name) {
			Some(own) => *own = binding,
			None => self.list.push(binding),
		}
	}

	/// Empties the table (`reinitKeyMaps`).
	pub fn clear(&mut self) {
		self.list.clear();
	}

	pub fn len(&self) -> usize {
		self.list.len()
	}

	/// The bindings, in the order the Lua added them.
	pub fn iter(&self) -> impl Iterator<Item = &KeyBinding> {
		self.list.iter()
	}

	pub fn is_empty(&self) -> bool {
		self.list.is_empty()
	}

	fn find(
		&self,
		name: &str,
	) -> Option<&KeyBinding> {
		self.list.iter().find(|own| own.name == name)
	}

	/// The primary code of an action, 0 when the table has no such action.
	pub fn key(
		&self,
		name: &str,
	) -> i32 {
		self.find(name).map_or(0, |binding| binding.key)
	}

	/// The alternate code of an action, 0 when there is none.
	pub fn alt_key(
		&self,
		name: &str,
	) -> i32 {
		self.find(name).map_or(0, |binding| binding.alt_key)
	}

	/// The binding of an action, or the empty binding.
	pub fn binding(
		&self,
		name: &str,
	) -> KeyBinding {
		self.find(name).cloned().unwrap_or_else(KeyBinding::empty)
	}

	/// The first binding stored with this primary code (the alternate is not indexed), or the empty binding.
	pub fn binding_for_key(
		&self,
		code: i32,
	) -> KeyBinding {
		self.list.iter().find(|own| own.key == code).cloned().unwrap_or_else(KeyBinding::empty)
	}

	/// Whether the action is bound to the code: its binding is valid and either of its codes is `code`.
	pub fn is_key(
		&self,
		name: &str,
		code: i32,
		held: &HeldKeys<'_>,
	) -> bool {
		self.find(name).is_some_and(|binding| {
			self.is_valid(binding, held) && (binding.key == code || binding.alt_key == code)
		})
	}

	/// Whether the binding may be reported down now (I29).
	pub fn is_valid(
		&self,
		binding: &KeyBinding,
		held: &HeldKeys<'_>,
	) -> bool {
		if binding.key == 0 && binding.alt_key == 0 {
			return false;
		}
		let mouse = |code: i32| code >= i32::from(MOUSE_KEY_BASE);
		if mouse(binding.alt_key) && (held.mouse_down)(binding.alt_key) || mouse(binding.key) {
			return true;
		}
		if let Some(valid) = modifier_key_rule(binding.key, held) {
			return valid;
		}
		if needs_missing_modifier(binding, held) {
			return false;
		}
		!self.a_better_match_exists(binding, held)
	}

	/// Another binding with the same primary key and a different modifier set exists, and it matches the held modifiers while this one does not.
	fn a_better_match_exists(
		&self,
		binding: &KeyBinding,
		held: &HeldKeys<'_>,
	) -> bool {
		let exact = held.modifiers();
		let here = binding.modifiers() == exact;
		self.list.iter().any(|other| {
			other.name != binding.name
				&& other.key == binding.key
				&& other.modifiers() != binding.modifiers()
				&& other.modifiers() == exact
				&& !here
		})
	}
}

/// A primary code that is a modifier key is valid only while a key of that modifier is down; none for any other code.
fn modifier_key_rule(
	key: i32,
	held: &HeldKeys<'_>,
) -> Option<bool> {
	let is = |keys: [u16; 2]| keys.iter().any(|&code| i32::from(code) == key);
	if is(SHIFT_KEYS) {
		Some(held.shift)
	} else if is(CONTROL_KEYS) {
		Some(held.ctrl)
	} else if is(ALT_KEYS) {
		Some(held.alt)
	} else {
		None
	}
}

fn needs_missing_modifier(
	binding: &KeyBinding,
	held: &HeldKeys<'_>,
) -> bool {
	(binding.shift && !held.shift) || (binding.ctrl && !held.ctrl) || (binding.alt && !held.alt)
}

#[cfg(test)]
mod tests {
	use super::*;

	fn bind(
		name: &str,
		key: i32,
		shift: bool,
	) -> KeyBinding {
		KeyBinding {
			name: name.to_owned(),
			key,
			alt_key: 0,
			shift,
			ctrl: false,
			alt: false,
		}
	}

	fn none_down(_: i32) -> bool {
		false
	}

	fn held(shift: bool) -> HeldKeys<'static> {
		HeldKeys {
			shift,
			ctrl: false,
			alt: false,
			mouse_down: &none_down,
		}
	}

	#[test]
	fn an_unknown_name_has_no_keys_and_the_empty_binding() {
		let table = KeyBindings::default();
		assert_eq!((table.key("Nope"), table.alt_key("Nope")), (0, 0));
		assert_eq!(table.binding("Nope"), KeyBinding::empty());
		assert!(!table.is_key("Nope", 0, &held(false)));
	}

	#[test]
	fn adding_a_name_again_replaces_its_keys() {
		let mut table = KeyBindings::default();
		table.add(bind("Jump", 36, false));
		table.add(bind("Jump", 50, false));
		assert_eq!((table.len(), table.key("Jump")), (1, 50));
	}

	#[test]
	fn the_lookup_by_code_gives_the_first_binding_with_that_primary_key() {
		let mut table = KeyBindings::default();
		table.add(bind("A", 36, false));
		table.add(bind("B", 36, true));
		assert_eq!(table.binding_for_key(36).name, "A");
		assert_eq!(table.binding_for_key(99), KeyBinding::empty());
	}

	#[test]
	fn a_plain_binding_is_valid_alone_and_the_shift_variant_only_with_shift() {
		let mut table = KeyBindings::default();
		table.add(bind("Plain", 36, false));
		table.add(bind("Shifted", 36, true));
		let (plain, shifted) = (table.binding("Plain"), table.binding("Shifted"));
		assert!(table.is_valid(&plain, &held(false)) && !table.is_valid(&shifted, &held(false)));
		assert!(!table.is_valid(&plain, &held(true)) && table.is_valid(&shifted, &held(true)));
	}

	#[test]
	fn a_plain_binding_stays_valid_under_shift_when_no_shift_variant_exists() {
		let mut table = KeyBindings::default();
		table.add(bind("Plain", 36, false));
		assert!(table.is_valid(&table.binding("Plain"), &held(true)));
	}

	#[test]
	fn a_binding_on_a_modifier_key_is_valid_only_while_it_is_held() {
		let mut table = KeyBindings::default();
		table.add(bind("Run", 42, false));
		assert!(!table.is_valid(&table.binding("Run"), &held(false)));
		assert!(table.is_valid(&table.binding("Run"), &held(true)));
	}

	#[test]
	fn a_binding_with_no_keys_is_never_valid_and_a_mouse_primary_always_is() {
		let mut table = KeyBindings::default();
		table.add(bind("Nothing", 0, false));
		table.add(bind("Click", 10_000, false));
		assert!(!table.is_valid(&table.binding("Nothing"), &held(false)));
		assert!(table.is_valid(&table.binding("Click"), &held(false)));
	}
}
