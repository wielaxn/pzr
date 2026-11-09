//! Typed reads of a client option's value text. The stock options hold their values as canonical text (`true`, `5`, `0.5`,
//! `50;75;125`); the typed groups read them here. A name the table does not have reads as the fallback, so a group never panics; the
//! tests of the groups check that every name they read is in the table.

use pz_data_options::ClientOptions;

/// A yes/no option.
pub fn flag(
	options: &ClientOptions,
	name: &str,
) -> bool {
	options.value(name) == Some("true")
}

/// A whole-number option (volumes, sizes, levels).
pub fn whole(
	options: &ClientOptions,
	name: &str,
) -> i64 {
	options.value(name).and_then(|text| text.parse().ok()).unwrap_or(0)
}

/// A decimal option.
pub fn decimal(
	options: &ClientOptions,
	name: &str,
) -> f64 {
	options.value(name).and_then(|text| text.parse().ok()).unwrap_or(0.0)
}

/// A text option.
pub fn text(
	options: &ClientOptions,
	name: &str,
) -> String {
	options.value(name).unwrap_or_default().to_owned()
}

/// A list of whole numbers separated by `;` (the zoom levels). A blank value is an empty list.
pub fn whole_list(
	options: &ClientOptions,
	name: &str,
) -> Vec<u32> {
	options
		.value(name)
		.unwrap_or_default()
		.split(';')
		.filter_map(|part| part.trim().parse().ok())
		.collect()
}

/// A list of yes/no values separated by `,` (one per player slot).
pub fn flag_list(
	options: &ClientOptions,
	name: &str,
) -> Vec<bool> {
	options.value(name).unwrap_or_default().split(',').map(|part| part.trim() == "true").collect()
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn values_are_read_by_their_kind() {
		let mut options = ClientOptions::new();
		options.set_text("zoomLevels2x", "50;75;125");
		options.set_text("autozoom", "true,false");
		assert!(flag(&options, "zoom"));
		assert_eq!(whole(&options, "soundVolume"), 10);
		assert_eq!(decimal(&options, "minChatOpaque"), 1.0);
		assert_eq!(text(&options, "screenFilter"), "nearest");
		assert_eq!(whole_list(&options, "zoomLevels2x"), [50, 75, 125]);
		assert_eq!(flag_list(&options, "autozoom"), [true, false, false, false]);
	}

	#[test]
	fn a_name_the_table_lacks_reads_as_nothing() {
		let options = ClientOptions::new();
		assert!(!flag(&options, "noSuchOption"));
		assert!(whole_list(&options, "noSuchOption").is_empty());
	}
}
