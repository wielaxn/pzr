//! One action state: its flags, tags and transitions (spec `spec/data/anim-sets.md` G1, `spec/sim/player-states.md` PS1).

use super::action_transition::ActionTransition;

/// A state of an action group.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ActionState {
	/// The folder's name, in the case the data writes it (lookups ignore case).
	pub name: String,
	pub is_sub_state: bool,
	pub is_sometimes_sub_state: bool,
	pub is_grappler_state: bool,
	/// Tags this state carries; a parent accepts it as a child when one of its child tags is among them (AS5).
	pub tags: Vec<String>,
	/// Tags of the states this state can hold as children.
	pub child_tags: Vec<String>,
	/// In the order they are tried: a larger condition priority first, then more conditions first, then file order (unconfirmed, see
	/// `ActionGroup::read`).
	pub transitions: Vec<ActionTransition>,
}

impl ActionState {
	/// AS5: this state can hold `child` when their tags meet and the child is not this state itself.
	pub fn can_hold(&self, child: &ActionState) -> bool {
		!self.name.eq_ignore_ascii_case(&child.name)
			&& self.child_tags.iter().any(|wanted| {
				child
					.tags
					.iter()
					.any(|tag| tag.eq_ignore_ascii_case(wanted))
			})
	}
}
