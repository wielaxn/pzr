//! The marker of a zombie that does not attack.

/// A zombie with this marker lunges and closes in on its target but never attacks or eats: it stands in contact with it. It is how a debug game
/// lets zombies chase the player with no bites.
// pzr:ext D1522 a zombie with this marker closes in on its target and stops in contact without attacking or eating; the original has no such switch
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct NoAttack;
