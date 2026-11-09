//! One binding of the stock's key bindings file.

/// What `Lua/keysB42.ini` says about one action: the key codes (the stock's own numbers, see `pz_input::stock_key_code`) and the
/// modifiers the binding needs held.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StockKeyBinding {
	/// The action's name as the file spells it (`Forward`, `Zoom in`).
	pub name: String,
	/// The key code (`key:`); 0 is unbound.
	pub key: u32,
	/// The alternate key code (`altCode:`); 0 is none.
	pub alt_key: u32,
	/// `shift:true`.
	pub shift: bool,
	/// `ctrl:true`.
	pub ctrl: bool,
	/// `alt:true`.
	pub alt: bool,
}

impl StockKeyBinding {
	/// Whether the binding needs a modifier key held with its key.
	pub fn needs_modifier(&self) -> bool {
		self.shift || self.ctrl || self.alt
	}
}
