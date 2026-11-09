//! Namespace paths: dotted words such as `faithful.sim.combat`. A namespace covers everything below it.
//!
//! The tree is not declared in one place. The built-in areas below are always valid, so a profile can name them
//! before any switch lives there; the crates that own switches add deeper leaves by naming them in their switches.

/// The root of every namespace. `faithful` includes every area.
pub const ROOT_NAMESPACE: &str = "faithful";

/// The namespace of the look-only fixes. The `faithful-cosmetic` profile excludes it.
pub const COSMETIC_NAMESPACE: &str = "faithful.render.cosmetic";

/// The namespace of the look-and-feel extras of the simulation (a wall clearance for the player): changes of how the player moves that
/// only make it look right. The `faithful-cosmetic` profile excludes it, so the player default has them on.
pub const SIM_COSMETIC_NAMESPACE: &str = "faithful.sim.cosmetic";

/// The namespace of the stock's sampling and filtering behaviours. The `faithful-cosmetic` profile excludes it too, so the player
/// default draws the cleaner picture: a quirk here (the stock's softer late pass) is off, a fix here (no blur) is on.
pub const SAMPLING_NAMESPACE: &str = "faithful.render.sampling";

/// Areas that are valid in a profile even when no switch has been declared in them yet.
pub const BUILT_IN_NAMESPACES: &[&str] = &[
	ROOT_NAMESPACE,
	"faithful.sim",
	"faithful.render",
	COSMETIC_NAMESPACE,
	SIM_COSMETIC_NAMESPACE,
	SAMPLING_NAMESPACE,
	"faithful.net",
	"faithful.data",
];

/// True when `text` is one or more words of lowercase letters, digits and hyphens joined by dots.
pub fn is_well_formed(text: &str) -> bool {
	!text.is_empty() && text.split('.').all(is_well_formed_word)
}

/// True when `text` is a non-empty word of lowercase letters, digits and hyphens that neither starts nor ends with
/// a hyphen. Slugs and profile names use the same spelling.
pub fn is_well_formed_word(text: &str) -> bool {
	let allowed = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-';
	!text.is_empty() && text.chars().all(allowed) && !text.starts_with('-') && !text.ends_with('-')
}

/// True when `ancestor` is `path` or one of its parents: `faithful.sim` covers `faithful.sim.combat`, and
/// `faithful.sim` does not cover `faithful.simulation`.
pub fn covers(
	ancestor: &str,
	path: &str,
) -> bool {
	match path.strip_prefix(ancestor) {
		Some("") => true,
		Some(rest) => rest.starts_with('.'),
		None => false,
	}
}

/// How specific a namespace is: the number of words in it. A deeper rule beats a shallower one.
pub fn depth(path: &str) -> usize {
	path.split('.').count()
}

/// The path and each of its parents, shortest first: `a.b.c` gives `a`, `a.b`, `a.b.c`.
pub fn with_parents(path: &str) -> Vec<&str> {
	path.match_indices('.').map(|(end, _)| &path[..end]).chain(std::iter::once(path)).collect()
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn a_namespace_covers_itself_and_what_is_below_it() {
		assert!(covers("faithful", "faithful"));
		assert!(covers("faithful.sim", "faithful.sim.combat"));
		assert!(covers("faithful", "faithful.sim.combat"));
	}

	#[test]
	fn a_namespace_does_not_cover_a_longer_word_or_a_sibling() {
		assert!(!covers("faithful.sim", "faithful.simulation"));
		assert!(!covers("faithful.sim", "faithful.render"));
		assert!(!covers("faithful.sim.combat", "faithful.sim"));
	}

	#[test]
	fn depth_counts_words() {
		assert_eq!(depth("faithful"), 1);
		assert_eq!(depth("faithful.sim.combat"), 3);
	}

	#[test]
	fn parents_come_shortest_first() {
		assert_eq!(
			with_parents("faithful.sim.combat"),
			["faithful", "faithful.sim", "faithful.sim.combat"]
		);
	}

	#[test]
	fn malformed_spellings_are_refused() {
		for bad in ["", ".", "a..b", "a.", "Faithful", "a b", "-a", "a-", "a_b"] {
			assert!(!is_well_formed(bad), "{bad:?} should be refused");
		}
		assert!(is_well_formed("faithful.render.cosmetic"));
		assert!(is_well_formed("faithful.sim.combat-2"));
	}
}
