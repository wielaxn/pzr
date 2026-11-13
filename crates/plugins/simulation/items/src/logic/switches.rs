//! The item rules' switches (`docs/design/engine-settings.md`, registry rows in `docs/parity/fixes.md`). A switch of kind `Quirk` reproduces the
//! original when on: `faithful` and `faithful-cosmetic` have it on, `clean` has it off. What items do is the server's to decide.

use pz_settings::{SwitchDecl, SwitchKind, SwitchScope};

/// Q332: removing an item by type text takes a use from an item with several uses and leaves it listed with no container link.
pub const REMOVE_BY_TEXT: &str = "quirk-item-remove-by-text";

/// Q334: the random colour function never draws the last of the named colours.
pub const RANDOM_COLOUR_SKIPS_LAST: &str = "quirk-item-random-colour-skips-last";
/// Q335: fabric rolls and yarn are coloured from the lipstick table.
pub const FABRIC_LIPSTICK_COLOURS: &str = "quirk-item-fabric-lipstick-colours";
/// Q336: a recipe clipping keeps the recipe's translated name in its learned list.
pub const CLIPPING_TRANSLATED_NAME: &str = "quirk-item-clipping-translated-name";
/// Q337: a magazine's date ignores its first year and limits only the year 1993.
pub const MAGAZINE_DATE_RANGE: &str = "quirk-item-magazine-date-range";

/// Every item switch, as the items plugin declares them to the registry.
pub const ITEM_SWITCHES: &[SwitchDecl] = &[
	SwitchDecl {
		registry_id: "Q332",
		slug: REMOVE_BY_TEXT,
		namespace: "faithful.items.remove-by-text",
		kind: SwitchKind::Quirk,
		description: "Removing an item by its type text takes one use from an item with several uses and leaves it in the container's list with no container link, as in the original. Off: the item keeps its link.",
		scope: SwitchScope::ServerWide,
		restart_required: false,
	},
	SwitchDecl {
		registry_id: "Q334",
		slug: RANDOM_COLOUR_SKIPS_LAST,
		namespace: "faithful.items.random-colour-skips-last",
		kind: SwitchKind::Quirk,
		description: "The random colour of umbrellas, guitar picks, rubber ducks, mugs, thread, toy cars and water dishes is drawn from all but the last of the 142 named colours, so Fruit Punch never comes up, as in the original. Off: every named colour can come up.",
		scope: SwitchScope::ServerWide,
		restart_required: false,
	},
	SwitchDecl {
		registry_id: "Q335",
		slug: FABRIC_LIPSTICK_COLOURS,
		namespace: "faithful.items.fabric-lipstick-colours",
		kind: SwitchKind::Quirk,
		description: "Fabric rolls and yarn take their colour from the lipstick colours (red and purple most often), as in the original. Off: they take the fabric roll colours (white, red, green, blue).",
		scope: SwitchScope::ServerWide,
		restart_required: false,
	},
	SwitchDecl {
		registry_id: "Q336",
		slug: CLIPPING_TRANSLATED_NAME,
		namespace: "faithful.items.clipping-translated-name",
		kind: SwitchKind::Quirk,
		description: "A cooking recipe clipping keeps the recipe's translated name in its list of learned recipes, as in the original. Off: it keeps the recipe id, as the schematics do.",
		scope: SwitchScope::ServerWide,
		restart_required: false,
	},
	SwitchDecl {
		registry_id: "Q337",
		slug: MAGAZINE_DATE_RANGE,
		namespace: "faithful.items.magazine-date-range",
		kind: SwitchKind::Quirk,
		description: "The date of a magazine ignores the magazine's own first year and only the year 1993 is limited to January to July, as in the original. Off: the date starts at the magazine's first year and the months of the start year are limited.",
		scope: SwitchScope::ServerWide,
		restart_required: false,
	},
];

#[cfg(test)]
mod tests {
	use pz_settings::{Registry, load};

	use super::*;
	use crate::logic::quirks::Quirks;

	fn quirks_of(profile: &str) -> Quirks {
		let registry =
			Registry::new(&[ITEM_SWITCHES]).expect("the item declarations are well formed");
		let settings = load(&registry, None, &[format!("profile={profile}")]).expect("settings");
		Quirks::from_settings(&settings)
	}

	#[test]
	fn the_faithful_profiles_keep_the_quirk_and_clean_drops_it() {
		assert!(quirks_of("faithful").remove_by_text_unlinks_item);
		assert!(quirks_of("faithful-cosmetic").remove_by_text_unlinks_item);
		assert!(!quirks_of("clean").remove_by_text_unlinks_item);
	}

	#[test]
	fn the_creation_quirks_are_kept_by_the_faithful_profiles_and_dropped_by_clean() {
		for profile in ["faithful", "faithful-cosmetic"] {
			let quirks = quirks_of(profile);
			assert!(quirks.random_colour_skips_last, "{profile}");
			assert!(quirks.fabric_colour_uses_lipstick_table, "{profile}");
			assert!(quirks.clipping_learns_translated_name, "{profile}");
			assert!(quirks.magazine_date_ignores_first_year, "{profile}");
		}
		let clean = quirks_of("clean");
		assert!(!clean.random_colour_skips_last);
		assert!(!clean.fabric_colour_uses_lipstick_table);
		assert!(!clean.clipping_learns_translated_name);
		assert!(!clean.magazine_date_ignores_first_year);
	}

	#[test]
	fn a_set_pair_overrides_the_profile() {
		let registry = Registry::new(&[ITEM_SWITCHES]).expect("ok");
		let pairs = ["profile=faithful".to_owned(), format!("{REMOVE_BY_TEXT}=false")];
		let settings = load(&registry, None, &pairs).expect("settings");
		assert!(!Quirks::from_settings(&settings).remove_by_text_unlinks_item);
	}
}
