//! The registry: every declared switch, checked once, in declaration order.

use std::collections::BTreeSet;

use crate::error::SettingsError;
use crate::namespace::{self, BUILT_IN_NAMESPACES, ROOT_NAMESPACE};
use crate::switch::SwitchDecl;

/// All switches of one run, collected from the crates that own them.
#[derive(Debug, Clone)]
pub struct Registry {
	switches: Vec<SwitchDecl>,
	namespaces: BTreeSet<String>,
}

impl Registry {
	/// Collects the declarations of every owner. Refuses malformed names, duplicate ids or slugs, and switches
	/// outside the `faithful` tree.
	pub fn new(declarations: &[&[SwitchDecl]]) -> Result<Registry, SettingsError> {
		let switches: Vec<SwitchDecl> = declarations
			.iter()
			.flat_map(|d| d.iter().copied())
			.collect();
		let mut ids = BTreeSet::new();
		let mut slugs = BTreeSet::new();
		for switch in &switches {
			check_names(switch)?;
			if !ids.insert(switch.registry_id) {
				return Err(SettingsError::DuplicateSwitchId {
					id: switch.registry_id.to_owned(),
				});
			}
			if !slugs.insert(switch.slug) {
				return Err(SettingsError::DuplicateSwitchSlug {
					slug: switch.slug.to_owned(),
				});
			}
		}
		let namespaces = known_namespaces(&switches);
		Ok(Registry {
			switches,
			namespaces,
		})
	}

	/// Every switch, in declaration order.
	pub fn switches(&self) -> &[SwitchDecl] {
		&self.switches
	}

	/// The switch with this slug.
	pub fn find(&self, slug: &str) -> Option<&SwitchDecl> {
		self.switches.iter().find(|s| s.slug == slug)
	}

	/// True when profiles may name this namespace.
	pub fn has_namespace(&self, path: &str) -> bool {
		self.namespaces.contains(path)
	}

	/// The valid namespaces, sorted, joined for an error message.
	pub fn known_namespaces_text(&self) -> String {
		self.namespaces
			.iter()
			.cloned()
			.collect::<Vec<_>>()
			.join(", ")
	}
}

fn check_names(switch: &SwitchDecl) -> Result<(), SettingsError> {
	let malformed = |what: &'static str, text: &str| SettingsError::MalformedName {
		what,
		text: text.to_owned(),
	};
	if !is_registry_id(switch.registry_id) {
		return Err(malformed("registry id", switch.registry_id));
	}
	if !namespace::is_well_formed_word(switch.slug) {
		return Err(malformed("switch slug", switch.slug));
	}
	if !namespace::is_well_formed(switch.namespace) {
		return Err(malformed("namespace", switch.namespace));
	}
	if !namespace::covers(ROOT_NAMESPACE, switch.namespace) {
		return Err(SettingsError::SwitchOutsideRoot {
			slug: switch.slug.to_owned(),
			namespace: switch.namespace.to_owned(),
		});
	}
	Ok(())
}

/// `Q` followed by one or more digits, then optionally one lowercase letter for a part of a row that has several switches
/// (`Q081a`).
fn is_registry_id(text: &str) -> bool {
	let Some(rest) = text.strip_prefix('Q') else {
		return false;
	};
	let digits = rest
		.strip_suffix(|c: char| c.is_ascii_lowercase())
		.unwrap_or(rest);
	!digits.is_empty() && digits.chars().all(|c| c.is_ascii_digit())
}

fn known_namespaces(switches: &[SwitchDecl]) -> BTreeSet<String> {
	let declared = switches
		.iter()
		.flat_map(|s| namespace::with_parents(s.namespace));
	BUILT_IN_NAMESPACES
		.iter()
		.copied()
		.chain(declared)
		.map(str::to_owned)
		.collect()
}
