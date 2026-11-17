/// One boolean option of the debug registry (spec/ui/debug-mode.md DB30 to DB32).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DebugOption {
	/// The dotted full name (`Terrain.RenderTiles.Cutaway`).
	pub name: String,
	/// What the option reads when nothing was stored, and what an option that is debug-only reads outside debug mode.
	pub default: bool,
	/// Whether the option answers its default whenever the process is not in debug mode, whatever was stored (DB31).
	pub debug_only: bool,
	/// The stored value.
	pub value: bool,
}
