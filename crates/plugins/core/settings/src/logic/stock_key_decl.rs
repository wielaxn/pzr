//! The declaration of a key action whose keys the stock decides.

/// A key action the stock binds in its own file (`Lua/keysB42.ini`). The crate that reads the action declares it, so the list of settings
/// can show it; the engine's own settings do not hold its keys, so the `[keys]` table of the settings file refuses it and only
/// `key.NAME=KEY` on the command line rebinds it, for one run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StockKeyDecl {
	/// The name `key.NAME=KEY` takes on the command line (lowercase words joined by hyphens).
	pub action: &'static str,
	/// The binding's name in the stock's file (`Zoom in`).
	pub binding: &'static str,
	/// The stock's default key code and alternate code (0 for none) as a fresh profile's file has them.
	pub default_codes: (u32, u32),
	/// One line, in gameplay terms, for the list.
	pub description: &'static str,
}
