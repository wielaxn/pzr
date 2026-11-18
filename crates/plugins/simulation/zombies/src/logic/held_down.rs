//! The marker of a character held down on the floor.

/// A character with this marker is alive and held down on the floor (knocked down, getting up or lying): zombies walk up to it and do not attack it
/// (ZC-RUN-1: 16 of 16 trials; the zombie did not eat a living player). The layer that knows the character's state puts it on and takes it off.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct HeldDown;
