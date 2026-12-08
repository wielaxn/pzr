//! The name the game reports for what a zombie is doing.

/// What `getCurrentStateName` answers for a zombie: the name of the state class the game reports (`AttackState`, `LungeState`, `WalkTowardState`,
/// `StaggerBackState`, `ZombieEatBodyState`, `ZombieIdleState`, `PathFindState`; spec `sim/zombie-crowd.md` "Lua-visible API"). Empty for a state the
/// specs give no name for. The plugin that owns the zombie keeps it up to date.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StateName(pub &'static str);

impl StateName {
	/// No name known yet.
	pub const UNKNOWN: StateName = StateName("");
}
