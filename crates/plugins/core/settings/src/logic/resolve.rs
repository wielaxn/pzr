//! Resolution: layers in, one boolean per switch out, each with the reason.
//!
//! The rules, in order:
//! 1. A layer that chooses a profile starts afresh (earlier includes, excludes and overrides are dropped), then the
//!    profile's rules, the layer's own rules and the layer's switch overrides are added.
//! 2. For each switch, the rule whose namespace covers the switch's leaf namespace and is the deepest wins; between
//!    rules of equal depth the later one wins (so a settings file can reverse a profile's rule on the same
//!    namespace). A covered switch gets its kind's faithful value when the rule includes, its clean value when it
//!    excludes; a switch no rule covers gets the clean value.
//! 3. A switch override replaces the value last of all.

use std::collections::BTreeMap;

use crate::logic::error::SettingsError;
use crate::logic::layer::Layer;
use crate::logic::namespace::{covers, depth, is_well_formed_word};
use crate::logic::profile::{Profile, Rule, built_in_profiles};
use crate::logic::registry::Registry;
use crate::logic::switch::SwitchDecl;

/// Why a switch has its value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reason {
	/// A layer set this switch by slug.
	Override {
		origin: String,
	},
	/// The deepest rule covering the switch's namespace.
	Rule {
		rule: Rule,
	},
	/// No rule covers the switch, so it has the clean value.
	NoRule,
	/// The server decided this server-wide switch (joined client).
	ServerValue,
	/// A stock server decides this server-wide switch and plays the original's rules (joined client).
	StockServer,
}

/// One switch with its resolved value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedSwitch {
	/// The declaration.
	pub decl: SwitchDecl,
	/// True when the quirk patch or fix is applied.
	pub value: bool,
	/// What decided the value.
	pub reason: Reason,
}

/// Every switch of the registry with a value, in declaration order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedSettings {
	pub(crate) profile: Option<String>,
	pub(crate) switches: Vec<ResolvedSwitch>,
}

impl ResolvedSettings {
	/// The name of the profile that applied last, if any layer chose one.
	pub fn profile(&self) -> Option<&str> {
		self.profile.as_deref()
	}

	/// Every switch, in declaration order.
	pub fn switches(&self) -> &[ResolvedSwitch] {
		&self.switches
	}

	/// The resolved switch with this slug.
	pub fn get(
		&self,
		slug: &str,
	) -> Option<&ResolvedSwitch> {
		self.switches.iter().find(|s| s.decl.slug == slug)
	}

	/// The value of the switch with this slug.
	pub fn value(
		&self,
		slug: &str,
	) -> Option<bool> {
		self.get(slug).map(|s| s.value)
	}
}

/// What the layers add up to before any switch is looked at.
struct Effective {
	profile: Option<String>,
	rules: Vec<Rule>,
	overrides: BTreeMap<String, (bool, String)>,
}

/// Resolves the layers (lowest first) for a server or a single-player run: every switch takes its value from the
/// layers. `custom_profiles` are the profiles a settings file defines; the built-in ones need not be passed.
pub fn resolve(
	registry: &Registry,
	custom_profiles: &[Profile],
	layers: &[Layer],
) -> Result<ResolvedSettings, SettingsError> {
	let profiles = all_profiles(registry, custom_profiles)?;
	let mut effective = Effective {
		profile: None,
		rules: Vec::new(),
		overrides: BTreeMap::new(),
	};
	for layer in layers {
		apply_layer(registry, &profiles, &mut effective, layer)?;
	}
	let switches = registry.switches().iter().map(|decl| decide(decl, &effective)).collect();
	Ok(ResolvedSettings {
		profile: effective.profile,
		switches,
	})
}

/// The built-in profiles plus the custom ones, each name once, each rule list valid.
fn all_profiles(
	registry: &Registry,
	custom: &[Profile],
) -> Result<Vec<Profile>, SettingsError> {
	let mut profiles = built_in_profiles();
	for profile in custom {
		let name_taken = profiles.iter().any(|p| p.name == profile.name);
		if name_taken {
			return Err(SettingsError::ProfileNameTaken {
				name: profile.name.clone(),
			});
		}
		if !is_well_formed_word(&profile.name) {
			return Err(SettingsError::MalformedName {
				what: "profile name",
				text: profile.name.clone(),
			});
		}
		check_rules(registry, &profile.rules())?;
		profiles.push(profile.clone());
	}
	Ok(profiles)
}

fn apply_layer(
	registry: &Registry,
	profiles: &[Profile],
	effective: &mut Effective,
	layer: &Layer,
) -> Result<(), SettingsError> {
	if let Some(name) = &layer.profile {
		let profile = profiles.iter().find(|p| &p.name == name).ok_or_else(|| {
			SettingsError::UnknownProfile {
				name: name.clone(),
				origin: layer.origin.clone(),
			}
		})?;
		let rules = profile.rules();
		check_rules(registry, &rules)?;
		effective.profile = Some(name.clone());
		effective.rules = rules;
		effective.overrides.clear();
	}
	let own_rules = layer.rules();
	check_rules(registry, &own_rules)?;
	effective.rules.extend(own_rules);
	for (slug, value) in &layer.switches {
		if registry.find(slug).is_none() {
			return Err(SettingsError::UnknownSwitch {
				slug: slug.clone(),
				origin: layer.origin.clone(),
				known: registry.slugs_text(),
			});
		}
		effective.overrides.insert(slug.clone(), (*value, layer.origin.clone()));
	}
	Ok(())
}

/// Rules from one source: every namespace must exist and none may be both included and excluded.
fn check_rules(
	registry: &Registry,
	rules: &[Rule],
) -> Result<(), SettingsError> {
	for rule in rules {
		if !registry.has_namespace(&rule.namespace) {
			return Err(SettingsError::UnknownNamespace {
				namespace: rule.namespace.clone(),
				origin: rule.origin.clone(),
				known: registry.known_namespaces_text(),
			});
		}
		let contradicted = rules
			.iter()
			.any(|other| other.namespace == rule.namespace && other.include != rule.include);
		if contradicted {
			return Err(SettingsError::ConflictingRule {
				namespace: rule.namespace.clone(),
				origin: rule.origin.clone(),
			});
		}
	}
	Ok(())
}

fn decide(
	decl: &SwitchDecl,
	effective: &Effective,
) -> ResolvedSwitch {
	if let Some((value, origin)) = effective.overrides.get(decl.slug) {
		return ResolvedSwitch {
			decl: *decl,
			value: *value,
			reason: Reason::Override {
				origin: origin.clone(),
			},
		};
	}
	match deepest_rule(&effective.rules, decl.namespace) {
		Some(rule) => ResolvedSwitch {
			decl: *decl,
			value: value_under_rule(decl, rule),
			reason: Reason::Rule {
				rule: rule.clone(),
			},
		},
		None => ResolvedSwitch {
			decl: *decl,
			value: decl.kind.clean_value(),
			reason: Reason::NoRule,
		},
	}
}

/// The rule covering `leaf` with the most words in its namespace; the later rule on a tie.
fn deepest_rule<'a>(
	rules: &'a [Rule],
	leaf: &str,
) -> Option<&'a Rule> {
	rules
		.iter()
		.enumerate()
		.filter(|(_, rule)| covers(&rule.namespace, leaf))
		.max_by_key(|(position, rule)| (depth(&rule.namespace), *position))
		.map(|(_, rule)| rule)
}

fn value_under_rule(
	decl: &SwitchDecl,
	rule: &Rule,
) -> bool {
	if rule.include {
		decl.kind.faithful_value()
	} else {
		decl.kind.clean_value()
	}
}
