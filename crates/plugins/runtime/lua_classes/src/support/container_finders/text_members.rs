//! The finders that take a type text and nothing else of the family's choices (CO7): `contains(text, ...)`, `findItem`, `Find`, `FindAll`,
//! `FindAndReturn`, `getItemsFrom*` and the item counts. Each is one search over the type text; where they differ is the reach and the
//! rule for broken items.

use pz_items::inventory::{ContainerId, ItemId, ItemSearch, SearchScope, Wanted};
use pz_lua::{Exception, Return};

use crate::support::builder::{ClassBuilder, Ctx};
use crate::support::container_args::this_container;
use crate::support::item_lists::{item_list, item_or_nil};
use crate::support::params::{BOOLEAN, INT, TEXT};

/// Adds the members that take a type text.
pub fn text_members(b: ClassBuilder) -> ClassBuilder {
	let b = contains_members(b);
	let b = first_members(b);
	let b = list_members(b);
	count_members(b)
}

/// How far a call with a "look in the bags too" argument reaches.
fn reach_of(with_bags: bool) -> SearchScope {
	if with_bags {
		SearchScope::WithBags
	} else {
		SearchScope::ThisContainer
	}
}

/// The search of a type text in the container the call was made on.
fn type_search(
	c: &Ctx<'_, '_>,
	scope: SearchScope,
) -> Result<(ContainerId, ItemSearch), Exception> {
	let search = ItemSearch::new(Wanted::type_text(c.text(0)?), scope);
	Ok((this_container(c)?, search))
}

fn found_items(
	c: &Ctx<'_, '_>,
	scope: SearchScope,
	skip_broken: bool,
) -> Result<Vec<ItemId>, Exception> {
	let (container, search) = type_search(c, scope)?;
	let world = c.host.world()?;
	Ok(world.items().find_items(container, &search.skipping_broken(skip_broken)))
}

/// The first item of the search; items at condition 0 are passed over unless `count_broken`.
fn first_found(
	c: &Ctx<'_, '_>,
	scope: SearchScope,
	count_broken: bool,
) -> Result<Option<ItemId>, Exception> {
	Ok(found_items(c, scope, !count_broken)?.first().copied())
}

fn contains_members(b: ClassBuilder) -> ClassBuilder {
	b.method("contains", &[TEXT], "boolean", |c| holds(c, SearchScope::ThisContainer, false))
		.method("contains", &[TEXT, BOOLEAN], "boolean", |c| holds(c, reach_of(c.bool(1)), false))
		.method("contains", &[TEXT, BOOLEAN, BOOLEAN], "boolean", |c| {
			holds(c, reach_of(c.bool(1)), c.bool(2))
		})
		.method("containsType", &[TEXT], "boolean", |c| holds(c, SearchScope::ThisContainer, false))
		.method("containsTypeRecurse", &[TEXT], "boolean", |c| {
			holds(c, SearchScope::WithBags, false)
		})
}

fn holds(
	c: &Ctx<'_, '_>,
	scope: SearchScope,
	count_broken: bool,
) -> Result<Return, Exception> {
	Ok(Return::Bool(first_found(c, scope, count_broken)?.is_some()))
}

fn first_members(b: ClassBuilder) -> ClassBuilder {
	b.method("findItem", &[TEXT, BOOLEAN, BOOLEAN], "InventoryItem", |c| {
		item_or_nil(c, first_found(c, reach_of(c.bool(1)), c.bool(2))?)
	})
	.method("getItemFromType", &[TEXT, BOOLEAN, BOOLEAN], "InventoryItem", |c| {
		item_or_nil(c, first_found(c, reach_of(c.bool(1)), c.bool(2))?)
	})
	.method("Find", &[TEXT], "InventoryItem", |c| {
		item_or_nil(c, first_found(c, SearchScope::ThisContainer, true)?)
	})
	.method("FindAndReturn", &[TEXT], "InventoryItem", |c| {
		item_or_nil(c, first_found(c, SearchScope::ThisContainer, true)?)
	})
}

fn list_members(b: ClassBuilder) -> ClassBuilder {
	b.method("FindAll", &[TEXT], "ArrayList", |c| all_found(c, SearchScope::ThisContainer))
		.method("FindAndReturn", &[TEXT, INT], "ArrayList", |c| {
			let wanted = usize::try_from(c.int(1)).unwrap_or(0);
			let items = found_items(c, SearchScope::ThisContainer, false)?;
			item_list(c, &items[..wanted.min(items.len())])
		})
		.method("getItemsFromType", &[TEXT], "ArrayList", |c| {
			all_found(c, SearchScope::ThisContainer)
		})
		.method("getItemsFromType", &[TEXT, BOOLEAN], "ArrayList", |c| {
			all_found(c, reach_of(c.bool(1)))
		})
		.method("getItemsFromFullType", &[TEXT], "ArrayList", |c| {
			all_found(c, SearchScope::ThisContainer)
		})
		.method("getItemsFromCategory", &[TEXT], "ArrayList", |c| {
			let container = this_container(c)?;
			let search = ItemSearch::new(
				Wanted::Category(c.text(0)?.to_owned()),
				SearchScope::ThisContainer,
			);
			let items = c.host.world()?.items().find_items(container, &search);
			item_list(c, &items)
		})
}

fn all_found(
	c: &Ctx<'_, '_>,
	scope: SearchScope,
) -> Result<Return, Exception> {
	item_list(c, &found_items(c, scope, false)?)
}

fn count_members(b: ClassBuilder) -> ClassBuilder {
	b.method("getItemCount", &[TEXT], "int", |c| count(c, SearchScope::ThisContainer))
		.method("getItemCount", &[TEXT, BOOLEAN], "int", |c| count(c, reach_of(c.bool(1))))
		.method("getItemCountRecurse", &[TEXT], "int", |c| count(c, SearchScope::WithBags))
		.method("getNumberOfItem", &[TEXT], "int", |c| count(c, SearchScope::ThisContainer))
		.method("getNumberOfItem", &[TEXT, BOOLEAN, BOOLEAN], "int", |c| {
			let scope = if c.bool(2) {
				SearchScope::OneLevelOfBags
			} else {
				SearchScope::ThisContainer
			};
			count(c, scope)
		})
}

fn count(
	c: &Ctx<'_, '_>,
	scope: SearchScope,
) -> Result<Return, Exception> {
	Ok(Return::Int(found_items(c, scope, false)?.len() as i64))
}
