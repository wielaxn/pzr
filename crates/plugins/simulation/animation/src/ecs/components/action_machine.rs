//! The action state machine of an actor.

use crate::types::ActionMachineState;

/// The actor's action state, its child states and the states before (animation-state AS4 to AS8).
#[derive(Debug, Clone, PartialEq)]
pub struct ActionMachine(pub ActionMachineState);
