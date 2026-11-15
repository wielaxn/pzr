//! R7 in the live game: whether a container takes an item. The engine's own rules (an animal goes nowhere, an only-accept category) come first; the accept
//! function is the shipped Lua one, called with the container and the item while the world is not borrowed (it reads both through the same API).

use pz_items::inventory::{ContainerId, ItemId};
use pz_lua::{Exception, Value};

use crate::support::builder::Ctx;
use crate::support::character_events::object_value;
use crate::support::item_lists::item_value;
use crate::support::target::Target;

/// What the world says about the question before any Lua runs: the engine's rules' answer, or the function to ask.
enum Question {
	Refused,
	Allowed,
	Ask(String),
}

// pzr:dev D580 a function name that leads to no function refuses nothing, and a function that raises an error refuses the item without a log line: the stock's answers are not measured (spec/QUESTIONS.md sim.items.accept.missing.001)
/// `isItemAllowed`: the engine's own rules, then the container's accept function if it has one; a function that fails or does not answer true refuses
/// the item, a name that leads to no function refuses nothing.
pub fn is_item_allowed(
	c: &Ctx<'_, '_>,
	container: ContainerId,
	item: ItemId,
) -> Result<bool, Exception> {
	match question(c, container, item)? {
		Question::Refused => Ok(false),
		Question::Allowed => Ok(true),
		Question::Ask(function) => ask(c, &function, container, item),
	}
}

fn question(
	c: &Ctx<'_, '_>,
	container: ContainerId,
	item: ItemId,
) -> Result<Question, Exception> {
	let world = c.host.world()?;
	let items = world.items();
	if !items.engine_allows(container, item) {
		return Ok(Question::Refused);
	}
	Ok(match items.accept_function_of(container) {
		Some(function) => Question::Ask(function.to_owned()),
		None => Question::Allowed,
	})
}

fn ask(
	c: &Ctx<'_, '_>,
	path: &str,
	container: ContainerId,
	item: ItemId,
) -> Result<bool, Exception> {
	let Some(function) = c.host.accept_functions().function(c.lua(), path) else {
		return Ok(true);
	};
	let answer =
		function.call(&[object_value(c, Target::Container(container))?, item_value(c, item)?]);
	Ok(answer.is_ok_and(|values| values.first().and_then(Value::as_bool) == Some(true)))
}
