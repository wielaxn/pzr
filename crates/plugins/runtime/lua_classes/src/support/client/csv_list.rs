//! The comma-separated lists of the options (spec/ui/core-and-misc-api.md N7, spec/data/sandbox-options.md D7).

/// The words of a comma-separated text with every white space character removed; an empty text gives one empty word.
pub fn split_csv_list(text: &str) -> Vec<String> {
	let without_spaces: String = text.chars().filter(|c| !c.is_whitespace()).collect();
	without_spaces.split(',').map(str::to_owned).collect()
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn white_space_is_removed_and_the_text_is_split_at_commas() {
		assert_eq!(split_csv_list("Base.A, Base.B ,Base.C"), ["Base.A", "Base.B", "Base.C"]);
	}

	#[test]
	fn an_empty_text_gives_one_empty_word() {
		assert_eq!(split_csv_list(""), [""]);
	}
}
