//! The Lua functions the finders call: a test that says whether an item counts, and a comparison that says which of two items is better.
//! An error raised inside such a function does not reach the caller (CO8, measured): the call counts as "no" and the search goes on; the
//! failure is written to the host's log.

use pz_items::inventory::ItemId;
use pz_lua::{Function, Value};

use crate::support::builder::Ctx;
use crate::support::item_lists::item_value;

/// A test function with the extra argument it is called with, when the finder has one.
pub struct ItemTest {
	pub function: Function,
	pub argument: Option<Value>,
}

impl ItemTest {
	/// Whether the function says yes (a value that is not nil and not false) for the item. A call that fails says no.
	pub fn passes(
		&self,
		c: &Ctx<'_, '_>,
		item: ItemId,
	) -> bool {
		let Ok(item) = item_value(c, item) else {
			return false;
		};
		let mut arguments = vec![item];
		arguments.extend(self.argument.clone());
		match self.function.call(&arguments) {
			Ok(results) => results.first().is_some_and(is_yes),
			Err(error) => {
				c.host
					.client()
					.log_line(format!("a finder's function failed: {}", error.message()));
				false
			}
		}
	}
}

fn is_yes(value: &Value) -> bool {
	!matches!(value, Value::Nil | Value::Bool(false))
}

/// What the comparison function says of two items: positive when the first is better. A failed call or a value that is no number says 0.
pub fn compare(
	c: &Ctx<'_, '_>,
	comparison: &Function,
	first: ItemId,
	second: ItemId,
) -> f64 {
	let (Ok(first), Ok(second)) = (item_value(c, first), item_value(c, second)) else {
		return 0.0;
	};
	match comparison.call(&[first, second]) {
		Ok(results) => results.first().and_then(Value::as_number).unwrap_or(0.0),
		Err(error) => {
			c.host.client().log_line(format!("a finder's comparison failed: {}", error.message()));
			0.0
		}
	}
}
