//! Which sub-layer slot plays which child state (animation-state AS8, AS27; weapon-melee PB2, PB3).
//!
//! A child state keeps its slot while it is a child, whatever happens to the children before it: a slot that lost its state keeps its place and
//! fades out, and the slots after it do not move. A swing's clip that is playing in the melee child's slot is therefore not made again when the
//! aim-strafe child before it goes (the player stops running, lets go of the aim input). A child state that holds no slot takes the slot its
//! position in the child list names when that slot is free, else a slot that has no state, else a slot whose state is no child any more (the
//! slot's old nodes are handed over, AS27), else a new slot.

/// The states of the sub-layers (layer 1 and up) after the child list changed, from the states they had.
pub fn sub_layer_states(
	current: &[Option<String>],
	children: &[&str],
) -> Vec<Option<String>> {
	let mut slots: Vec<Option<String>> = current.to_vec();
	let mut kept = vec![false; slots.len()];
	let mut waiting = Vec::new();
	for (position, child) in children.iter().enumerate() {
		match slot_playing(&slots, child) {
			Some(slot) => kept[slot] = true,
			None => waiting.push((position, *child)),
		}
	}
	for (position, child) in waiting {
		let slot = free_slot(&slots, &kept, position).unwrap_or_else(|| {
			slots.push(None);
			kept.push(false);
			slots.len() - 1
		});
		slots[slot] = Some(child.to_owned());
		kept[slot] = true;
	}
	for (slot, state) in slots.iter_mut().enumerate() {
		if !kept[slot] {
			*state = None;
		}
	}
	slots
}

/// The slot whose state is `child`.
fn slot_playing(
	slots: &[Option<String>],
	child: &str,
) -> Option<usize> {
	slots.iter().position(|state| state.as_deref().is_some_and(|name| name.eq_ignore_ascii_case(child)))
}

/// The slot a new child takes: the one of its position, a slot with no state, or the first that no child keeps.
fn free_slot(
	slots: &[Option<String>],
	kept: &[bool],
	position: usize,
) -> Option<usize> {
	if position < slots.len() && !kept[position] {
		return Some(position);
	}
	let unkept = || (0..slots.len()).filter(|slot| !kept[*slot]);
	unkept().find(|slot| slots[*slot].is_none()).or_else(|| unkept().next())
}

#[cfg(test)]
mod tests {
	use super::*;

	fn states(names: &[&str]) -> Vec<Option<String>> {
		names.iter().map(|name| (!name.is_empty()).then(|| (*name).to_owned())).collect()
	}

	#[test]
	fn a_child_keeps_its_slot_when_the_child_before_it_goes() {
		let now = sub_layer_states(&states(&["aim-strafe", "melee"]), &["melee"]);
		assert_eq!(now, states(&["", "melee"]));
	}

	#[test]
	fn children_in_order_fill_the_slots_in_order() {
		let now = sub_layer_states(&[], &["aim-strafe", "melee"]);
		assert_eq!(now, states(&["aim-strafe", "melee"]));
	}

	#[test]
	fn a_replaced_child_takes_the_slot_of_the_one_it_replaced() {
		let now = sub_layer_states(&states(&["turningMovement180", "melee"]), &["turningIdle180", "melee"]);
		assert_eq!(now, states(&["turningIdle180", "melee"]));
	}

	#[test]
	fn a_new_child_takes_a_slot_without_a_state_before_a_new_one() {
		let now = sub_layer_states(&states(&["", "melee"]), &["melee", "turning"]);
		assert_eq!(now, states(&["turning", "melee"]));
	}

	#[test]
	fn a_slot_whose_child_went_is_given_to_the_next_child_that_has_none() {
		let now = sub_layer_states(&states(&["aim-strafe", "melee"]), &["melee", "turning"]);
		assert_eq!(now, states(&["turning", "melee"]));
	}
}
