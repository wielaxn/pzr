//! The events of the window states' nodes that wait for the update's window step.

use crate::types::AnimationEvent;

/// The window events the nodes fired, kept from the system that heard them to the one that acts on them: the window step runs after the nodes have
/// played and empties the list.
#[derive(Debug, Default)]
pub struct WindowEvents(pub Vec<AnimationEvent>);
