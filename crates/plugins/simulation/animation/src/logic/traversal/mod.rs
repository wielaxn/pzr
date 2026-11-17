//! The traversal states of the local player: the variables they read, what entering and leaving one sets, and what each state does to
//! movement and collision (player-traversal TV16, TV30 to TV37, TV42; player-states PS15).
//!
//! - [`variables`]: the names of the 41 traversal variables a player publishes, and their starting values.
//! - [`state_effects`]: which states ignore movement and which are not collidable.
//! - [`enter`]: what entering a state sets (TV31, TV16).
//! - [`fall`]: what a fall's reports set (`bFalling`, the severity, the landing's flag).
//! - [`leave`]: what leaving a state clears (TV31).
//! - [`vault`]: how a vault the player starts is told to the machine (TV6).

pub mod enter;
pub mod fall;
pub mod leave;
pub mod state_effects;
pub mod variables;
pub mod vault;

use crate::ecs::components::animation_variables::AnimationVariables;
use pz_player::HeldKeys;

/// The variables of the traversal states change as the action state changes from `from` to `to`: `from` is cleared, then `to` is set up.
/// A swap between the ladder's two states keeps the climb (TV20: the machine swaps the state at once and keeps the height), so the
/// ladder's flags are left as they are and only the direction changes.
pub fn change_state(
	from: &str,
	to: &str,
	held: HeldKeys,
	variables: &mut AnimationVariables,
) {
	if state_effects::is_ladder(from) && state_effects::is_ladder(to) {
		enter::set_ladder_direction(to, variables);
		return;
	}
	leave::leave_state(from, variables);
	crate::logic::window_states::leave_state(from, variables);
	enter::enter_state(to, held, variables);
}
