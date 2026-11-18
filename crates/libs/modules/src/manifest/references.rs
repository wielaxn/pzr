//! The names a manifest uses for modules: the namespace rule and the node names of the order and conflict lists (spec PM2.2, PM3.2).

use crate::manifest::{NodeName, VANILLA};
use crate::refusal::{Refusal, RefusalKind};

/// The words no module may use as its namespace; `vanilla` belongs to the shim alone (spec PM2.2).
pub const RESERVED_NAMESPACES: [&str; 7] =
	["vanilla", "pzr", "engine", "core", "lua", "game", "std"];

const NAMESPACE_MIN_CHARS: usize = 2;
const NAMESPACE_MAX_CHARS: usize = 32;

/// True for `[a-z][a-z0-9_]{1,31}`.
pub fn is_namespace(text: &str) -> bool {
	let mut chars = text.chars();
	let starts_right = chars.next().is_some_and(|c| c.is_ascii_lowercase());
	let length = text.chars().count();
	starts_right
		&& (NAMESPACE_MIN_CHARS..=NAMESPACE_MAX_CHARS).contains(&length)
		&& text
			.chars()
			.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
}

/// A namespace named in a list of this manifest: a valid namespace, or `vanilla`.
pub(super) fn module_reference(text: &str, section: &str) -> Result<String, Refusal> {
	if text == VANILLA || is_namespace(text) {
		return Ok(text.to_owned());
	}
	Err(Refusal::new(
		RefusalKind::BadValue,
		format!("`{section}` names `{text}`, which is not a module namespace"),
	))
}

/// A node named in `[order]`: a namespace, `vanilla`, or `mod:<id>`.
pub(super) fn node_name(text: &str, section: &str) -> Result<NodeName, Refusal> {
	if let Some(id) = text.strip_prefix("mod:") {
		if id.is_empty() {
			return Err(Refusal::new(
				RefusalKind::BadValue,
				format!("`{section}` names `mod:` with no mod id"),
			));
		}
		return Ok(NodeName::Mod(id.to_owned()));
	}
	if text == VANILLA {
		return Ok(NodeName::Vanilla);
	}
	module_reference(text, section).map(NodeName::Module)
}
