//! The keys bound to the client's actions.

use pz_input::PhysicalKey;

use crate::types::client_action::ClientAction;
use crate::types::modified_key::ModifiedKey;

/// Which keys drive which actions. One action may have several keys and a key drives one action.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeyBindings {
	/// Each pair: a key and the action it drives, in the order they are bound.
	pub pairs: Vec<(PhysicalKey, ClientAction)>,
	/// Each pair: a key that needs modifier keys held with it, and the action it drives. While one is down it is not the plain key of the
	/// same key code.
	pub modified: Vec<(ModifiedKey, ClientAction)>,
	/// What the stock's bindings file asked for that this client cannot do (a key it has no input for); each is also a reason an action
	/// has other keys than the file says.
	pub notes: Vec<String>,
}
