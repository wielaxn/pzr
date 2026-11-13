//! Why the client is starting its Lua world: the process just began, a game was left, or the Lua asked for a reset (spec/ui/boot-and-flow.md B14b, B25).

/// The reason for the start of a Lua world.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum StartKind {
	/// The process start: the sound banks load and the window reports its size before the boot ends.
	#[default]
	ProcessStart,
	/// A game was left: the Lua world is new, the boot event fires, then the screens begin again at the terms screen.
	AfterGame,
	/// `getCore():ResetLua(mods, reason)`: as after a game, and `OnResetLua(reason)` fires last.
	AfterReset(String),
}
