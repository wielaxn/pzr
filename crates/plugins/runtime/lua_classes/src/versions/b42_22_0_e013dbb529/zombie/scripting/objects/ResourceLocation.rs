//! The Lua class `zombie.scripting.objects.ResourceLocation`: the `namespace:path` key of a registry entry (spec/sim/live-start.md LS31). `of(text)` splits
//! the text at its first colon; a text with no colon is in the default namespace.

use std::rc::Rc;

use pz_lua::{ClassDef, Return};

use crate::support::client::state_class::StateClass;
use crate::support::client::{ClientState, SharedClient};
use crate::support::host::Host;
use crate::support::params::TEXT;

pub const LONG_NAME: &str = "zombie.scripting.objects.ResourceLocation";
pub const CLASS_NAME: &str = "ResourceLocation";
/// The namespace of a text that names none.
const DEFAULT_NAMESPACE: &str = "base";
const NAMESPACE_SEPARATOR: char = ':';

pub fn build(host: &Rc<Host>) -> ClassDef {
	build_over(host.client())
}

/// The key a text names, with its namespace written out.
fn key_of(text: &str) -> String {
	match text.split_once(NAMESPACE_SEPARATOR) {
		Some(_) => text.to_owned(),
		None => format!("{DEFAULT_NAMESPACE}{NAMESPACE_SEPARATOR}{text}"),
	}
}

fn namespace_of(key: &str) -> &str {
	key.split_once(NAMESPACE_SEPARATOR).map_or(DEFAULT_NAMESPACE, |(namespace, _)| namespace)
}

fn path_of(key: &str) -> &str {
	key.split_once(NAMESPACE_SEPARATOR).map_or(key, |(_, path)| path)
}

/// The class over the client state of one VM.
pub fn build_over(client: &SharedClient) -> ClassDef {
	StateClass::<ClientState>::new(client, CLASS_NAME, LONG_NAME)
		.static_fn("of", &[TEXT], CLASS_NAME, |c| {
			let key = key_of(c.text(0).unwrap_or_default());
			Ok(c.state.resource_locations.make(CLASS_NAME, key))
		})
		.method("getNamespace", &[], "String", |c| {
			let key = c.state.resource_locations.with(c.call(), |key| key.clone())?;
			Ok(Return::Text(namespace_of(&key).to_owned()))
		})
		.method("getPath", &[], "String", |c| {
			let key = c.state.resource_locations.with(c.call(), |key| key.clone())?;
			Ok(Return::Text(path_of(&key).to_owned()))
		})
		.method("toString", &[], "String", |c| {
			Ok(Return::Text(c.state.resource_locations.with(c.call(), |key| key.clone())?))
		})
		.describe(|state, raw| {
			state.resource_locations.peek(raw, |key| key.clone()).unwrap_or_default()
		})
		.build()
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn a_text_with_no_colon_is_in_the_default_namespace() {
		assert_eq!(key_of("Hammer"), "base:Hammer");
		assert_eq!(namespace_of("base:Hammer"), "base");
		assert_eq!(path_of("base:Hammer"), "Hammer");
	}

	#[test]
	fn a_text_with_a_colon_keeps_its_namespace() {
		assert_eq!(key_of("mymod:Hammer"), "mymod:Hammer");
		assert_eq!(namespace_of("mymod:Hammer"), "mymod");
		assert_eq!(key_of("a:b:c"), "a:b:c");
		assert_eq!(path_of("a:b:c"), "b:c");
	}
}
