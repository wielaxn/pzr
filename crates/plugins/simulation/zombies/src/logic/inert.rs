//! The marker of a zombie that does nothing of its own.

/// Marks a zombie that has no senses: it notices no player and hears no sound, so it stays in the idle goal it was made in and is only
/// acted upon (hit, knocked down, killed). The zombie testbed puts it on the zombies it places.
// pzr:ext D1500 the inert marker: a zombie with this marker sees and hears nothing; the original has no such switch (its debug "useless" flag is not measured beyond "does not wander")
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Inert;
