//! What one call of a finder asks: the search, the functions, the count and the list to fill, read from the arguments in the order
//! [`Finder::params`] lists them.

use pz_items::inventory::{ContainerId, ItemSearch, SearchScope, Wanted};
use pz_lua::{Exception, Function, Value};

use super::finder::{Finder, Middle, Reach};
use super::lua_calls::ItemTest;
use crate::support::builder::Ctx;
use crate::support::container_args::this_container;
use crate::support::host::fail;

/// One call of a finder.
pub struct Request {
	pub container: ContainerId,
	pub search: ItemSearch,
	/// The function that says which items count, with its extra argument.
	pub test: Option<ItemTest>,
	/// The function that says which of two items is better.
	pub comparison: Option<Function>,
	/// How many matches `getSome` gives at most.
	pub count: i64,
	/// The raw name of the list the caller handed in to be filled.
	pub list: Option<u64>,
}

impl Request {
	/// Reads the arguments of a call of `finder`.
	pub fn read(
		c: &Ctx<'_, '_>,
		finder: &Finder,
	) -> Result<Request, Exception> {
		let mut next = Cursor(0);
		let wanted = read_wanted(c, finder, &mut next)?;
		let test = read_test(c, finder, &mut next)?;
		let count = read_count(c, finder, &mut next);
		let comparison = read_comparison(c, finder, &mut next)?;
		Ok(Request {
			container: this_container(c)?,
			search: ItemSearch::new(wanted, scope_of(finder.reach)),
			test,
			comparison,
			count,
			list: c.host_object_raw(next.0),
		})
	}
}

/// The position of the next argument to read.
struct Cursor(usize);

impl Cursor {
	/// The position of the argument to read now; the cursor moves on.
	fn take(&mut self) -> usize {
		self.0 += 1;
		self.0 - 1
	}
}

fn scope_of(reach: Reach) -> SearchScope {
	match reach {
		Reach::Here => SearchScope::ThisContainer,
		Reach::Recurse => SearchScope::WithBags,
	}
}

fn read_wanted(
	c: &Ctx<'_, '_>,
	finder: &Finder,
	next: &mut Cursor,
) -> Result<Wanted, Exception> {
	if finder.middle == Middle::Tag {
		return Ok(Wanted::Tag(tag_text(c, next.take())?));
	}
	if finder.middle == Middle::Category {
		return Ok(Wanted::Category(c.text(next.take())?.to_owned()));
	}
	if finder.has_type_text() {
		return Ok(Wanted::type_text(c.text(next.take())?));
	}
	Ok(Wanted::Anything)
}

/// The stored form of a tag argument: what the tag object prints as.
pub(crate) fn tag_text(
	c: &Ctx<'_, '_>,
	index: usize,
) -> Result<String, Exception> {
	let value = c.value_arg(index).ok_or_else(|| fail("the tag is missing"))?;
	let Ok(Value::Function(tostring)) = c.lua().globals().get_str("tostring") else {
		return Err(fail("no function tostring"));
	};
	let printed = tostring.call(&[value]).map_err(|error| fail(error.message()))?;
	printed.first().and_then(Value::as_text).ok_or_else(|| fail("the tag does not print"))
}

fn read_test(
	c: &Ctx<'_, '_>,
	finder: &Finder,
	next: &mut Cursor,
) -> Result<Option<ItemTest>, Exception> {
	if !finder.has_function() {
		return Ok(None);
	}
	let function = function_arg(c, next.take())?;
	let argument = if finder.takes_function_argument() {
		c.value_arg(next.take())
	} else {
		None
	};
	Ok(Some(ItemTest {
		function,
		argument,
	}))
}

fn read_count(
	c: &Ctx<'_, '_>,
	finder: &Finder,
	next: &mut Cursor,
) -> i64 {
	if !finder.takes_count() {
		return 0;
	}
	c.int(next.take())
}

fn read_comparison(
	c: &Ctx<'_, '_>,
	finder: &Finder,
	next: &mut Cursor,
) -> Result<Option<Function>, Exception> {
	if !finder.has_comparison() {
		return Ok(None);
	}
	function_arg(c, next.take()).map(Some)
}

fn function_arg(
	c: &Ctx<'_, '_>,
	index: usize,
) -> Result<Function, Exception> {
	match c.value_arg(index) {
		Some(Value::Function(function)) => Ok(function),
		_ => Err(fail(format!("argument {} is not a function", index + 1))),
	}
}
