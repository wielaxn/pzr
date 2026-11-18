//! Which zombies a session runs.

/// The zombies of a session: the population of the sandbox's options, which stands still and is not drawn, or none of it with the zombie rules and the fight
/// running so that zombies placed by a debug tool can be hit.
// pzr:ext D1510 a debug session has no zombie population and runs the zombie rules and the fight for the zombies a tester places (inert, hit by a debug call); the original's single player has its population, with behaviour
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SessionZombies {
	/// The population the sandbox options ask for, made round the player; it does not think or move.
	#[default]
	Population,
	/// No population; the zombie rules, the path service and the fight run for the zombies a host places.
	PlacedTargets,
}
