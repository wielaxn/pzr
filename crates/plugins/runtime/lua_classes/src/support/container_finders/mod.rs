//! The finder family of `ItemContainer` (spec: sim/inventory-engine.md CO7, CO8): about 150 members that are one search with a choice of the
//! match (a type text, a category, a tag, or a Lua function), the reach (this container, or the bags too: `Recurse`) and the result (the
//! first, some, all, a count, yes or no, the best). [`Finder`] names the choices and makes the member names and signatures; [`run`] is the
//! one search every member runs; `text_members` are the members that take only a type text.
//!
//! The signatures the scanned Lua uses and the measured forms are exact. The argument order of the forms nothing in the scanned Lua calls
//! follows one rule (match, function, its extra argument, the count, the comparison function, then an optional list); that rule is not
//! measured (QUESTIONS "The finder family").

mod finder;
mod lua_calls;
pub(crate) mod request;
mod run;
mod text_members;

use finder::Finder;

use crate::support::builder::ClassBuilder;
use crate::support::params::class;

/// Adds every member of the family.
pub fn finder_members(b: ClassBuilder) -> ClassBuilder {
	let b = Finder::all().into_iter().fold(b, add_finder);
	text_members::text_members(b)
}

fn add_finder(
	b: ClassBuilder,
	finder: Finder,
) -> ClassBuilder {
	let name = finder.name();
	let params = finder.params();
	let b = b.method(&name, &params, finder.returns(), move |c| run::run(c, &finder));
	if !finder.takes_list() {
		return b;
	}
	let mut with_list = params;
	with_list.push(class("ArrayList"));
	b.method(&name, &with_list, finder.returns(), move |c| run::run(c, &finder))
}
