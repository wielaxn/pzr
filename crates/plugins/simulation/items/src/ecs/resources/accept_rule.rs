//! The rule that says whether a container's accept function lets an item in.

use crate::logic::inventory::{AcceptAnything, ItemAcceptor};

/// The rule that answers a container's accept function (R7). The default accepts anything; the Lua boundary installs the shipped
/// functions by inserting its own before the plugin is built, or by replacing the value.
pub struct AcceptRule(pub Box<dyn ItemAcceptor>);

impl Default for AcceptRule {
	fn default() -> AcceptRule {
		AcceptRule(Box::new(AcceptAnything))
	}
}
