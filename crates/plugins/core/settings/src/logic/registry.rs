//! The registry: every declared switch, checked once, in declaration order.

use std::collections::BTreeSet;

use crate::logic::error::SettingsError;
use crate::logic::key_decl::KeyDecl;
use crate::logic::namespace::{self, BUILT_IN_NAMESPACES, ROOT_NAMESPACE};
use crate::logic::number_decl::NumberDecl;
use crate::logic::stock_key_decl::StockKeyDecl;
use crate::logic::switch::SwitchDecl;

/// All switches of one run, collected from the crates that own them.
#[derive(Debug, Clone)]
pub struct Registry {
	switches: Vec<SwitchDecl>,
	namespaces: BTreeSet<String>,
	numbers: Vec<NumberDecl>,
	keys: Vec<KeyDecl>,
	stock_keys: Vec<StockKeyDecl>,
}

impl Registry {
	/// Collects the declarations of every owner. Refuses malformed names, duplicate ids or slugs, and switches
	/// outside the `faithful` tree.
	pub fn new(declarations: &[&[SwitchDecl]]) -> Result<Registry, SettingsError> {
		let switches: Vec<SwitchDecl> =
			declarations.iter().flat_map(|d| d.iter().copied()).collect();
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
			numbers: Vec::new(),
			keys: Vec::new(),
			stock_keys: Vec::new(),
		})
	}

	/// This registry with the numbers of every owner added.
	pub fn with_numbers(
		mut self,
		declarations: &[&[NumberDecl]],
	) -> Registry {
		self.numbers = declarations.iter().flat_map(|d| d.iter().copied()).collect();
		self
	}

	/// This registry with the key actions of every owner added.
	pub fn with_keys(
		mut self,
		declarations: &[&[KeyDecl]],
	) -> Registry {
		self.keys = declarations.iter().flat_map(|d| d.iter().copied()).collect();
		self
	}

	/// This registry with the key actions the stock owns added: the stock keeps those bindings in its own file
	/// (`Lua/keysB42.ini`), so they are not declared here with keys of ours. They are accepted as `key.NAME=KEY` on the command line (a
	/// binding for one run) and refused in the settings file's `[keys]` table.
	pub fn with_stock_keys(
		mut self,
		declarations: &[&[StockKeyDecl]],
	) -> Registry {
		self.stock_keys = declarations.iter().flat_map(|d| d.iter().copied()).collect();
		self
	}

	/// The key actions the stock owns, in declaration order.
	pub fn stock_keys(&self) -> &[StockKeyDecl] {
		&self.stock_keys
	}

	/// Every declared number, in declaration order.
	pub fn numbers(&self) -> &[NumberDecl] {
		&self.numbers
	}

	/// Every declared key action, in declaration order.
	pub fn keys(&self) -> &[KeyDecl] {
		&self.keys
	}

	/// The slugs of all switches, sorted, joined for an error message.
	pub fn slugs_text(&self) -> String {
		sorted_text(self.switches.iter().map(|s| s.slug))
	}

	/// The names of all numbers, sorted, joined for an error message.
	pub fn number_names_text(&self) -> String {
		sorted_text(self.numbers.iter().map(|n| n.name))
	}

	/// The names of all key actions of ours, sorted, joined for an error message.
	pub fn key_actions_text(&self) -> String {
		sorted_text(self.keys.iter().map(|k| k.action))
	}

	/// The names of every key action the command line accepts (ours and the stock's), sorted, joined for an error message.
	pub fn all_key_actions_text(&self) -> String {
		sorted_text(
			self.keys.iter().map(|k| k.action).chain(self.stock_keys.iter().map(|k| k.action)),
		)
	}

	/// Every switch, in declaration order.
	pub fn switches(&self) -> &[SwitchDecl] {
		&self.switches
	}

	/// The switch with this slug.
	pub fn find(
		&self,
		slug: &str,
	) -> Option<&SwitchDecl> {
		self.switches.iter().find(|s| s.slug == slug)
	}

	/// True when profiles may name this namespace.
	pub fn has_namespace(
		&self,
		path: &str,
	) -> bool {
		self.namespaces.contains(path)
	}

	/// The valid namespaces, sorted, joined for an error message.
	pub fn known_namespaces_text(&self) -> String {
		self.namespaces.iter().cloned().collect::<Vec<_>>().join(", ")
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
	let digits = rest.strip_suffix(|c: char| c.is_ascii_lowercase()).unwrap_or(rest);
	!digits.is_empty() && digits.chars().all(|c| c.is_ascii_digit())
}

fn known_namespaces(switches: &[SwitchDecl]) -> BTreeSet<String> {
	let declared = switches.iter().flat_map(|s| namespace::with_parents(s.namespace));
	BUILT_IN_NAMESPACES.iter().copied().chain(declared).map(str::to_owned).collect()
}

fn sorted_text<'a>(words: impl Iterator<Item = &'a str>) -> String {
	let mut words: Vec<&str> = words.collect();
	words.sort_unstable();
	words.join(", ")
}
