//! Which animation set and action group an actor uses.

/// The name of the actor's animation set and action group (`player`, `zombie`, `zombie-crawler`, an animal's name); the key into the
/// `AnimationLibrary` (animation-state AS2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnimationKind(pub String);
