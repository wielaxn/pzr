//! Finding an option by name when the name is typed by a person: letter case does not matter, and a miss lists the nearest names.

/// How many near names an error lists.
const NEAR_NAMES_SHOWN: usize = 6;

/// The name as the file spells it, for a name typed in any letter case.
pub fn canonical_name<'a>(
	names: impl IntoIterator<Item = &'a str>,
	wanted: &str,
) -> Option<&'a str> {
	names.into_iter().find(|name| name.eq_ignore_ascii_case(wanted))
}

/// Names that contain the typed text, or the typed text contains, to help a person who mistyped.
pub fn near_names<'a>(
	names: impl IntoIterator<Item = &'a str>,
	wanted: &str,
) -> Vec<String> {
	let wanted = wanted.to_ascii_lowercase();
	names
		.into_iter()
		.filter(|name| {
			let name = name.to_ascii_lowercase();
			name.contains(&wanted) || wanted.contains(&name)
		})
		.take(NEAR_NAMES_SHOWN)
		.map(str::to_owned)
		.collect()
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn a_name_is_found_in_any_letter_case_and_spelled_as_the_file_does() {
		let names = ["toggleToRun", "zoom"];
		assert_eq!(canonical_name(names, "TOGGLETORUN"), Some("toggleToRun"));
		assert_eq!(canonical_name(names, "toggle"), None);
	}

	#[test]
	fn a_miss_lists_names_that_look_like_it() {
		let names = ["toggleToRun", "toggleToSprint", "zoom"];
		assert_eq!(near_names(names, "toggle"), ["toggleToRun", "toggleToSprint"]);
	}
}
