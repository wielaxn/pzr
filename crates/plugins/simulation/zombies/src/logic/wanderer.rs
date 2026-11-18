//! The marker of a zombie that wanders when it has nothing to do.

use pz_core::Tick;

/// A zombie with this component wanders: once it has been idle for a while it picks a square near its own and walks there (ZC21). A zombie
/// without it stays where it is until it notices or hears something.
// pzr:dev D1520 a zombie wanders only when it carries this marker; the testbed gives it to its active zombies and the population's zombies never wander (the original's idle zombies wander unless they are indoor zombies)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Wanderer {
	/// When the zombie sets off, once drawn; `None` while it is busy or has not drawn its wait yet.
	pub next_at: Option<Tick>,
}
