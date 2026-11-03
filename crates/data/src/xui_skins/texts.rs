//! The texts a skin's names go through (spec xui-skins.md K6, K17).

use crate::tables::TranslationTable;

/// K17: keys starting with this are looked up in the entity text table.
const ENTITY_KEY_PREFIX: &str = "EC_";
const LINE_BREAK_TAGS: [&str; 2] = ["<br>", "<BR>"];
/// K19: the recipe-table key of the name an entity with no display name gets.
pub const DEFAULT_ENTITY_NAME_KEY: &str = "Entity_DisplayName_Default";

/// The install's text tables a skin's names need.
#[derive(Debug, Clone, Copy)]
pub struct SkinTexts<'a> {
    /// `Recipes.json`.
    pub recipe_names: &'a TranslationTable,
    /// `Entity.json`.
    pub entity_texts: &'a TranslationTable,
}

impl SkinTexts<'_> {
    /// K6: the text without its spaces is looked up as a recipe name; a translation that differs from the
    /// spaceless text (ignoring case) is the name, otherwise the text as written.
    pub fn display_name(&self, written: &str) -> String {
        let spaceless = written.replace(' ', "");
        match self.recipe_names.text(&spaceless) {
            Some(translated)
                if !translated.is_empty() && !translated.eq_ignore_ascii_case(&spaceless) =>
            {
                translated.to_owned()
            }
            _ => written.to_owned(),
        }
    }

    /// K17: a text key goes through the translator; a key with no translation comes back as the key and `<br>`
    /// becomes a line break.
    pub fn translate(&self, key: &str) -> String {
        if !key.starts_with(ENTITY_KEY_PREFIX) {
            return key.to_owned();
        }
        match self.entity_texts.text(key) {
            Some(text) if !text.is_empty() => LINE_BREAK_TAGS
                .iter()
                .fold(text.to_owned(), |t, tag| t.replace(tag, "\n")),
            _ => key.to_owned(),
        }
    }

    /// The name of an entity style as Lua gets it: `DisplayName` resolved (K6), then translated (K17). None when
    /// the style has no display name; K19 then uses [`DEFAULT_ENTITY_NAME_KEY`].
    pub fn entity_name(&self, written: Option<&str>) -> Option<String> {
        written.map(|w| self.translate(&self.display_name(w)))
    }

    /// K19: the name of an entity recipe whose style has this display name.
    pub fn recipe_name(&self, written: Option<&str>) -> Option<String> {
        self.entity_name(written).or_else(|| {
            self.recipe_names
                .text(DEFAULT_ENTITY_NAME_KEY)
                .map(str::to_owned)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tables() -> (TranslationTable, TranslationTable) {
        (
            TranslationTable::from_json(
                r#"{"AdvancedForge":"Advanced Forge!","Same":"same","Entity_DisplayName_Default":"Thing"}"#,
            ),
            TranslationTable::from_json(r#"{"EC_Key":"one<br>two<BR>three","EC_Empty":""}"#),
        )
    }

    #[test]
    fn a_display_name_without_spaces_is_looked_up_as_a_recipe_name() {
        let (recipes, entities) = tables();
        let texts = SkinTexts {
            recipe_names: &recipes,
            entity_texts: &entities,
        };
        assert_eq!(texts.display_name("Advanced Forge"), "Advanced Forge!");
        // A translation equal to the spaceless text (ignoring case) keeps the text as written.
        assert_eq!(texts.display_name("Sa me"), "Sa me");
        assert_eq!(texts.display_name("No Such"), "No Such");
    }

    #[test]
    fn keys_with_the_entity_prefix_are_translated_and_others_pass_through() {
        let (recipes, entities) = tables();
        let texts = SkinTexts {
            recipe_names: &recipes,
            entity_texts: &entities,
        };
        assert_eq!(texts.translate("EC_Key"), "one\ntwo\nthree");
        assert_eq!(texts.translate("EC_Empty"), "EC_Empty");
        assert_eq!(texts.translate("EC_Missing"), "EC_Missing");
        assert_eq!(
            texts.translate("Entity_Desc_Default"),
            "Entity_Desc_Default"
        );
    }

    #[test]
    fn an_entity_without_a_display_name_gets_the_default_recipe_name() {
        let (recipes, entities) = tables();
        let texts = SkinTexts {
            recipe_names: &recipes,
            entity_texts: &entities,
        };
        assert_eq!(texts.recipe_name(None).as_deref(), Some("Thing"));
        assert_eq!(
            texts.recipe_name(Some("Advanced Forge")).as_deref(),
            Some("Advanced Forge!")
        );
    }
}
