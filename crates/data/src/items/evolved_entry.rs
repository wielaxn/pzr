//! One entry of an item's `EvolvedRecipe` list: the recipe (or template) it joins, the amount it uses and whether
//! it counts as cooked (spec evolved-recipes.md L1 to L3).

use super::values::read_integer;

/// Separates the recipe key from the amount.
const USE_SEPARATOR: char = ':';
/// Separates the amount from the flags after it.
const FLAG_SEPARATOR: char = '|';
/// The flag that marks an entry as cooked (case-sensitive).
const COOKED_FLAG: &str = "Cooked";

/// L3: keys written under an older name reach the recipes of their new name.
const KEY_RENAMES: [(&str, &str); 5] = [
    ("RicePot", "Rice"),
    ("RicePan", "Rice"),
    ("PastaPot", "Pasta"),
    ("PastaPan", "Pasta"),
    ("Roasted Vegetables", "Stir fry"),
];

/// An item's entry for one recipe key.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EvolvedRecipeEntry {
    /// The recipe name or template the entry names, after the renames of L3.
    pub recipe_key: String,
    /// L2: the amount of the recipe's capacity the item uses; no amount means 0.
    pub use_amount: i32,
    /// L2: marked `|Cooked`.
    pub cooked: bool,
}

/// L1, L2: reads one list element. `None` when the amount is not an integer (the item is then removed).
pub fn parse_evolved_recipe_entry(element: &str) -> Option<EvolvedRecipeEntry> {
    let mut pieces = element.split(USE_SEPARATOR);
    let key = pieces.next().unwrap_or_default();
    let recipe_key = renamed(key).to_owned();
    let Some(after_key) = pieces.next() else {
        return Some(EvolvedRecipeEntry {
            recipe_key,
            use_amount: 0,
            cooked: false,
        });
    };
    let mut flags = after_key.split(FLAG_SEPARATOR);
    let use_amount = read_integer(flags.next().unwrap_or_default())?;
    let cooked = flags.any(|flag| flag == COOKED_FLAG);
    Some(EvolvedRecipeEntry {
        recipe_key,
        use_amount,
        cooked,
    })
}

fn renamed(key: &str) -> &str {
    KEY_RENAMES
        .iter()
        .find(|(old, _)| *old == key)
        .map_or(key, |(_, new)| new)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(key: &str, use_amount: i32, cooked: bool) -> Option<EvolvedRecipeEntry> {
        Some(EvolvedRecipeEntry {
            recipe_key: key.to_owned(),
            use_amount,
            cooked,
        })
    }

    #[test]
    fn amount_and_cooked_flag_are_read() {
        assert_eq!(
            parse_evolved_recipe_entry("Soup:5|Cooked"),
            entry("Soup", 5, true)
        );
        assert_eq!(
            parse_evolved_recipe_entry("Soup:-1"),
            entry("Soup", -1, false)
        );
        assert_eq!(
            parse_evolved_recipe_entry("Soup:3|Raw|cooked"),
            entry("Soup", 3, false)
        );
    }

    #[test]
    fn no_amount_means_zero() {
        assert_eq!(parse_evolved_recipe_entry("Soup"), entry("Soup", 0, false));
    }

    #[test]
    fn only_the_text_between_the_first_two_colons_is_the_amount() {
        assert_eq!(
            parse_evolved_recipe_entry("Soup:4:junk"),
            entry("Soup", 4, false)
        );
    }

    #[test]
    fn bad_amounts_are_refused() {
        for bad in [
            "Soup:x",
            "Soup:",
            "Soup:Cooked|5",
            "Soup: 8 ",
            "Soup:1.5",
            "Soup:99999999999",
        ] {
            assert_eq!(parse_evolved_recipe_entry(bad), None, "{bad}");
        }
    }

    #[test]
    fn old_names_are_renamed_exactly() {
        assert_eq!(
            parse_evolved_recipe_entry("RicePot:2"),
            entry("Rice", 2, false)
        );
        assert_eq!(
            parse_evolved_recipe_entry("Roasted Vegetables:4"),
            entry("Stir fry", 4, false)
        );
        assert_eq!(
            parse_evolved_recipe_entry("ricepot:2"),
            entry("ricepot", 2, false)
        );
    }
}
