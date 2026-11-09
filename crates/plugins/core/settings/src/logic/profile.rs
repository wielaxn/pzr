//! Profiles: a name and lists of namespaces to include and exclude. A profile is data; the three built-in ones
//! below are not special in the code, and a settings file adds more by name.
//!
//! A namespace in `include` makes the switches under it reproduce the original (quirk patches on, fixes off). A
//! switch under no included namespace gets the clean value. The most specific namespace covering a switch decides.

/// Every parity harness and heatmap check forces this one.
pub const FAITHFUL_PROFILE: &str = "faithful";
/// The player-facing default: faithful except for the look-only fixes (`faithful.render.cosmetic`, `faithful.sim.cosmetic`) and the stock's sampling
/// behaviours (`faithful.render.sampling`), which give the cleaner picture.
pub const FAITHFUL_COSMETIC_PROFILE: &str = "faithful-cosmetic";
/// Nothing included: quirk patches off, fixes on.
pub const CLEAN_PROFILE: &str = "clean";
/// The profile used when nothing chooses one.
pub const DEFAULT_PROFILE: &str = FAITHFUL_COSMETIC_PROFILE;

/// One include or exclude, remembered with where it came from so that `explain` can say.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rule {
	/// The namespace the rule covers, with everything below it.
	pub namespace: String,
	/// True for an include, false for an exclude.
	pub include: bool,
	/// Where the rule came from, such as `profile faithful` or `settings file`.
	pub origin: String,
}

/// A named set of includes and excludes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Profile {
	/// The one name of the profile.
	pub name: String,
	/// Namespaces that reproduce the original.
	pub include: Vec<String>,
	/// Namespaces carved out of an include (or left clean).
	pub exclude: Vec<String>,
}

impl Profile {
	/// A profile from string slices.
	pub fn new(
		name: &str,
		include: &[&str],
		exclude: &[&str],
	) -> Profile {
		Profile {
			name: name.to_owned(),
			include: include.iter().map(|s| (*s).to_owned()).collect(),
			exclude: exclude.iter().map(|s| (*s).to_owned()).collect(),
		}
	}

	/// The where-from label of this profile's rules.
	pub fn origin(&self) -> String {
		format!("profile {}", self.name)
	}

	/// The profile's includes then excludes as rules.
	pub fn rules(&self) -> Vec<Rule> {
		rules_from_lists(&self.include, &self.exclude, &self.origin())
	}
}

/// Includes then excludes, all labelled with one origin.
pub fn rules_from_lists(
	include: &[String],
	exclude: &[String],
	origin: &str,
) -> Vec<Rule> {
	let rule = |namespace: &String, include: bool| Rule {
		namespace: namespace.clone(),
		include,
		origin: origin.to_owned(),
	};
	include.iter().map(|n| rule(n, true)).chain(exclude.iter().map(|n| rule(n, false))).collect()
}

/// `faithful`, `faithful-cosmetic` and `clean`.
pub fn built_in_profiles() -> Vec<Profile> {
	use crate::logic::namespace::{
		COSMETIC_NAMESPACE, ROOT_NAMESPACE, SAMPLING_NAMESPACE, SIM_COSMETIC_NAMESPACE,
	};
	vec![
		Profile::new(FAITHFUL_PROFILE, &[ROOT_NAMESPACE], &[]),
		Profile::new(
			FAITHFUL_COSMETIC_PROFILE,
			&[ROOT_NAMESPACE],
			&[COSMETIC_NAMESPACE, SIM_COSMETIC_NAMESPACE, SAMPLING_NAMESPACE],
		),
		Profile::new(CLEAN_PROFILE, &[], &[]),
	]
}
