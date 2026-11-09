//! What a key code of the stock's key bindings file stands for here.

use crate::types::physical_key::PhysicalKey;

/// One key code of `keysB42.ini`, read as the engine's input sees it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StockKeyCode {
	/// 0: the action has no key.
	Unbound,
	/// A key or mouse button this engine has.
	Key(PhysicalKey),
	/// A code the stock can bind that this engine has no input for (a Japanese keyboard key, a Windows key, a function key above
	/// F12, a mouse button after the middle one) or a number that is no code at all.
	Unsupported(u32),
}
