//! The declaration of one key action: what the action is called and which keys drive it by default.

/// One action whose keys the player may change, declared by the crate that reads the keys.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyDecl {
	/// The action's name in the `[keys]` table and as `key.NAME=KEY` on the command line (lowercase words joined by hyphens).
	pub action: &'static str,
	/// The keys that drive it unless the settings say otherwise, by name (`Left Shift`, `C`, `Up`).
	pub default_keys: &'static [&'static str],
	/// One line, in gameplay terms, for the list.
	pub description: &'static str,
}
