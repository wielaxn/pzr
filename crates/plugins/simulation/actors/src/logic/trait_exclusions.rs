//! The traits a trait excludes once granted traits are counted (spec character-definitions.md C7).

use pz_data_characters::character_definitions::CharacterDefinition;

/// C7: walks the definitions in creation order. When a definition receives a granted trait, for every other
/// definition that exists at that moment, if one excludes the other, each gets the other's type appended to its
/// list when it is not there yet. One step runs for each granted trait.
pub fn close_exclusions(definitions: &mut [CharacterDefinition]) {
	for created in 0..definitions.len() {
		let steps = definitions[created].granted_traits.len();
		for _ in 0..steps {
			close_for(definitions, created);
		}
	}
}

/// One step for the definition at `created`, over the definitions up to and including it.
fn close_for(
	definitions: &mut [CharacterDefinition],
	created: usize,
) {
	for other in 0..created {
		let linked = excludes(&definitions[..=created], created, other)
			|| excludes(&definitions[..=created], other, created);
		if linked {
			add_exclusion(definitions, created, other);
			add_exclusion(definitions, other, created);
		}
	}
}

/// C7: "A excludes B": B's type is in A's list, or in the list of one of A's granted traits' definitions.
fn excludes(
	existing: &[CharacterDefinition],
	a: usize,
	b: usize,
) -> bool {
	let b_type = existing[b].type_id.as_str();
	let a_definition = &existing[a];
	a_definition.lists_as_excluded(b_type)
		|| a_definition.granted_traits.iter().any(|granted| {
			existing
				.iter()
				.find(|d| d.type_id == *granted)
				.is_some_and(|d| d.lists_as_excluded(b_type))
		})
}

fn add_exclusion(
	definitions: &mut [CharacterDefinition],
	target: usize,
	excluded: usize,
) {
	let type_id = definitions[excluded].type_id.clone();
	if !definitions[target].mutually_exclusive.contains(&type_id) {
		definitions[target].mutually_exclusive.push(type_id);
	}
}

#[cfg(test)]
mod tests {
	use pz_data::script::read_generic_block;
	use pz_data_characters::character_definitions::DefinitionKind;

	use super::*;

	/// Trait definitions in the given order, as the registry would have created them.
	fn definitions(blocks: &[&str]) -> Vec<CharacterDefinition> {
		blocks
			.iter()
			.map(|text| {
				let block = read_generic_block(text).unwrap();
				CharacterDefinition::read(DefinitionKind::Trait, &block).unwrap()
			})
			.collect()
	}

	const STRONG: &str = "character_trait_definition a { CharacterTrait = base:strong, MutuallyExclusiveTraits = base:weak, }";
	const WEAK: &str = "character_trait_definition b { CharacterTrait = base:weak, MutuallyExclusiveTraits = base:strong, }";
	const FIT: &str =
		"character_trait_definition c { CharacterTrait = base:fit, GrantedTraits = base:strong, }";

	#[test]
	fn a_granted_trait_brings_its_exclusions_to_the_trait_that_grants_it() {
		// `fit` grants `strong`, which excludes `weak`: `fit` excludes `weak` too and `weak` learns about `fit`.
		let mut list = definitions(&[STRONG, WEAK, FIT]);
		close_exclusions(&mut list);
		assert_eq!(list[2].mutually_exclusive, vec!["base:weak"]);
		assert_eq!(list[1].mutually_exclusive, vec!["base:strong", "base:fit"]);
		assert_eq!(list[0].mutually_exclusive, vec!["base:weak"]);
	}

	#[test]
	fn the_exclusions_close_only_over_definitions_created_before_the_granting_trait() {
		let mut list = definitions(&[FIT, STRONG, WEAK]);
		close_exclusions(&mut list);
		assert!(list.iter().all(|d| d.type_id == "base:fit" || d.mutually_exclusive.len() == 1));
		assert!(list[0].mutually_exclusive.is_empty());
	}

	#[test]
	fn closing_twice_does_not_repeat_a_type() {
		let mut list = definitions(&[STRONG, WEAK, FIT]);
		close_exclusions(&mut list);
		close_exclusions(&mut list);
		assert_eq!(list[1].mutually_exclusive, vec!["base:strong", "base:fit"]);
	}
}
