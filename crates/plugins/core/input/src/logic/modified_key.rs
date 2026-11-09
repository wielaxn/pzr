//! A key that counts only while some modifier keys are held (shift, control or alt, the left or the right one).

use crate::ecs::resources::input_map::ResourceInputMap;
use crate::logic::input_map::{input_map_bind_button, input_map_bind_chord_taking};
use crate::types::action::Action;
use crate::types::modifier_set::ModifierSet;
use crate::types::physical_key::{Chord, PhysicalKey};

/// Binds `key` to an action while the modifiers are held. With no modifier this is a plain button binding.
///
/// Each modifier is met by either of its two keys, so one binding becomes a chord for every choice of left and right keys. While the
/// modified key is down it is taken from the plain bindings of the same key (the one with the modifiers wins), but the modifier keys
/// keep driving their own actions: holding shift with a key that needs shift still runs.
pub fn input_map_bind_modified_key(
	input_map: &mut ResourceInputMap,
	action: Action,
	modifiers: ModifierSet,
	key: PhysicalKey,
) {
	let modifiers = modifiers.without_the_modifier_of(key);
	if modifiers.is_empty() {
		input_map_bind_button(input_map, action, key);
		return;
	}
	for modifier_keys in modifier_choices(modifiers) {
		let mut chord = modifier_keys;
		chord.push(key);
		input_map_bind_chord_taking(input_map, action, &chord, &[key]);
	}
}

/// Every way to meet the modifiers with one key each.
fn modifier_choices(modifiers: ModifierSet) -> Vec<Chord> {
	let mut choices: Vec<Chord> = vec![Vec::new()];
	for [left, right] in modifiers.key_pairs() {
		choices = choices
			.into_iter()
			.flat_map(|so_far| [left, right].map(|side| [so_far.clone(), vec![side]].concat()))
			.collect();
	}
	choices
}
