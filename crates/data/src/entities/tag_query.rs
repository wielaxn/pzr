//! Recipe tag queries: which craft recipes a bench offers (spec entity-components.md C6).

use crate::recipes::CraftRecipe;

const TAG_SEPARATOR: char = ';';
const BLACKLIST_MARK: char = '-';

/// A whitelist and a blacklist of recipe tags, lower case, sorted, duplicates kept.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TagQuery {
    pub whitelist: Vec<String>,
    /// `None` when the text has no `-`.
    pub blacklist: Option<Vec<String>>,
}

impl TagQuery {
    /// C6: the text before a `-` is the whitelist and the `;` list after it the blacklist; each tag is trimmed
    /// and lower-cased; each list is sorted in plain string order. A text starting with `-` has no whitelist.
    pub fn parse(text: &str) -> TagQuery {
        let text = text.trim();
        let (white, black) = match text.split_once(BLACKLIST_MARK) {
            Some((white, rest)) => {
                // Only the text up to a second `-` is the blacklist.
                let black = rest.split(BLACKLIST_MARK).next().unwrap_or("");
                (white, Some(black))
            }
            None => (text, None),
        };
        TagQuery {
            whitelist: sorted_tags(white),
            blacklist: black.map(sorted_tags),
        }
    }

    /// C6: the formatted text, `<white>` or `<white>-<black>`, tags joined with `;`.
    pub fn formatted(&self) -> String {
        let white = self.whitelist.join(";");
        match &self.blacklist {
            Some(black) => format!("{white}-{}", black.join(";")),
            None => white,
        }
    }

    /// C6: a recipe matches when it has at least one whitelist tag (or the whitelist is empty) and none of the
    /// blacklist tags.
    pub fn matches(&self, recipe_tags: &[String]) -> bool {
        let has = |tag: &String| recipe_tags.iter().any(|t| t.to_lowercase() == *tag);
        let wanted = self.whitelist.is_empty() || self.whitelist.iter().any(has);
        let refused = self.blacklist.as_ref().is_some_and(|b| b.iter().any(has));
        wanted && !refused
    }

    /// The recipes of `recipes` (in their list order) that match.
    pub fn matching<'r>(&self, recipes: &'r [CraftRecipe]) -> Vec<&'r CraftRecipe> {
        recipes.iter().filter(|r| self.matches(&r.tags)).collect()
    }
}

fn sorted_tags(list: &str) -> Vec<String> {
    let mut tags: Vec<String> = list
        .split(TAG_SEPARATOR)
        .map(|tag| tag.trim().to_lowercase())
        .collect();
    // An empty list is no tag at all; a text like `a;;b` keeps its empty piece.
    if tags.len() == 1 && tags[0].is_empty() {
        tags.clear();
    }
    tags.sort();
    tags
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tags_are_trimmed_lowered_sorted_and_duplicates_kept() {
        let query = TagQuery::parse("Forge ; primitiveforge ; FORGE ; advancedforge");
        assert_eq!(
            query.formatted(),
            "advancedforge;forge;forge;primitiveforge"
        );
    }

    #[test]
    fn a_dash_splits_the_whitelist_from_the_blacklist() {
        assert_eq!(
            TagQuery::parse("forge-primitiveforge").formatted(),
            "forge-primitiveforge"
        );
        assert_eq!(TagQuery::parse("-forge").formatted(), "-forge");
        assert_eq!(TagQuery::parse("-forge").whitelist, Vec::<String>::new());
        assert_eq!(TagQuery::parse("Forge-b;A").formatted(), "forge-a;b");
    }

    #[test]
    fn a_recipe_needs_one_whitelist_tag_and_no_blacklist_tag() {
        let tags = |list: &[&str]| list.iter().map(|t| (*t).to_owned()).collect::<Vec<_>>();
        let query = TagQuery::parse("forge;anvil-hot");
        assert!(query.matches(&tags(&["Forge"])));
        assert!(!query.matches(&tags(&["forge", "hot"])));
        assert!(!query.matches(&tags(&["other"])));
        assert!(TagQuery::parse("-hot").matches(&tags(&["other"])));
        assert!(!TagQuery::parse("nothing").matches(&[]));
    }
}
