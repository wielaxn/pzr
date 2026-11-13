//! Running a finder: the items its match finds, in search order, put through its function one at a time, and the result its outcome asks for.
//! The function is called in list order and no more often than the outcome needs (measured: a first match stops the calls at the match,
//! a count calls it on every item of this container).

use pz_items::inventory::ItemId;
use pz_lua::{Exception, HOST_OBJECT_KIND, HandleBits, Return};

use super::finder::{Finder, Middle, Outcome};
use super::lua_calls::compare;
use super::request::Request;
use crate::support::builder::Ctx;
use crate::support::host::fail;
use crate::support::item_lists::{item_list, item_or_nil, item_value};

/// The class name of the lists the host makes.
const LIST_CLASS: &str = "ArrayList";

/// Runs one call of the finder.
pub fn run(
	c: &Ctx<'_, '_>,
	finder: &Finder,
) -> Result<Return, Exception> {
	let request = Request::read(c, finder)?;
	let candidates = {
		let world = c.host.world()?;
		world.items().find_items(request.container, &request.search)
	};
	let mut passing = candidates
		.into_iter()
		.filter(|&item| request.test.as_ref().is_none_or(|test| test.passes(c, item)));
	match finder.outcome {
		Outcome::First => item_or_nil(c, passing.next()),
		Outcome::Contains => Ok(Return::Bool(passing.next().is_some())),
		Outcome::Count => Ok(Return::Int(passing.count() as i64)),
		Outcome::Some => {
			let wanted = usize::try_from(request.count).unwrap_or(0);
			list_result(c, &request, &passing.take(wanted).collect::<Vec<_>>())
		}
		Outcome::All => list_result(c, &request, &passing.collect::<Vec<_>>()),
		Outcome::Best => {
			let best = best_of(c, finder, &request, passing)?;
			item_or_nil(c, best)
		}
	}
}

/// The best of the items: the one with the highest condition (the first of equals), or the one the comparison function prefers (an item
/// replaces the best so far when the function, asked with the item first, says positive).
fn best_of(
	c: &Ctx<'_, '_>,
	finder: &Finder,
	request: &Request,
	items: impl Iterator<Item = ItemId>,
) -> Result<Option<ItemId>, Exception> {
	if finder.middle == Middle::Condition {
		let items: Vec<ItemId> = items.collect();
		return highest_condition(c, &items);
	}
	let comparison = request.comparison.as_ref().ok_or_else(|| fail("no comparison function"))?;
	let mut best: Option<ItemId> = None;
	for item in items {
		if best.is_none_or(|held| compare(c, comparison, item, held) > 0.0) {
			best = Some(item);
		}
	}
	Ok(best)
}

/// The item with the highest condition; the first of equals.
fn highest_condition(
	c: &Ctx<'_, '_>,
	items: &[ItemId],
) -> Result<Option<ItemId>, Exception> {
	let world = c.host.world()?;
	let store = world.items();
	let condition_of = |item: ItemId| store.item(item).condition().current();
	let mut best: Option<ItemId> = None;
	for &item in items {
		if best.is_none_or(|held| condition_of(item) > condition_of(held)) {
			best = Some(item);
		}
	}
	Ok(best)
}

/// The list result: the list the caller handed in with the items added, or a new list.
fn list_result(
	c: &Ctx<'_, '_>,
	request: &Request,
	items: &[ItemId],
) -> Result<Return, Exception> {
	let Some(raw) = request.list else {
		return item_list(c, items);
	};
	let values = items.iter().map(|&item| item_value(c, item)).collect::<Result<Vec<_>, _>>()?;
	c.host
		.client()
		.lists
		.with_raw(c.lua(), raw, |list| list.extend(values))
		.ok_or_else(|| fail("the list to fill is not a list of this API"))?;
	Ok(Return::Object {
		bits: HandleBits {
			raw,
			kind: HOST_OBJECT_KIND,
		},
		class: LIST_CLASS.to_owned(),
	})
}
