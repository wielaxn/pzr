//! The named lookups of the translator: item, recipe, moveable and other names. spec: data.translations.001 K3.
//!
//! They return the stored text as it is (with its `%1$s` markers) and do not convert line breaks.

use super::translator::Translator;

/// The display name of an item script, when the item exists (supplied by the caller from the item scripts).
pub type ScriptDisplayName<'a> = &'a dyn Fn(&str) -> Option<String>;

impl Translator {
    /// `getItemNameFromFullType`: the table's text for the full type, else the item script's display name, else the
    /// full type. A name without a `.` gives nothing.
    pub fn item_name_from_full_type(
        &self,
        full_type: &str,
        script_name: ScriptDisplayName<'_>,
    ) -> Option<String> {
        if !full_type.contains('.') {
            return None;
        }
        Some(
            self.stored("ItemName", full_type)
                .map(str::to_owned)
                .unwrap_or_else(|| script_name(full_type).unwrap_or_else(|| full_type.to_owned())),
        )
    }

    /// `getRecipeDisplayName` / `Translator.getRecipeName`: the stored text, or the name when it is missing or empty.
    pub fn recipe_name(&self, name: &str) -> String {
        non_empty_or(self.stored("Recipes", name), name)
    }

    /// `Translator.getRecipeGroupName`.
    pub fn recipe_group_name(&self, name: &str) -> String {
        non_empty_or(self.stored("RecipeGroups", name), name)
    }

    /// `Translator.getItemEvolvedRecipeName`: from the evolved recipe names; missing gives the item's display name
    /// (as `item_name_from_full_type`). A name without a `.` gives nothing.
    pub fn item_evolved_recipe_name(
        &self,
        full_type: &str,
        script_name: ScriptDisplayName<'_>,
    ) -> Option<String> {
        if !full_type.contains('.') {
            return None;
        }
        match self.stored("EvolvedRecipeName", full_type) {
            Some(text) => Some(text.to_owned()),
            None => self.item_name_from_full_type(full_type, script_name),
        }
    }

    /// `getItemText` / `Translator.getDisplayItemName`: the name with spaces and `-` turned into `_` is the key in
    /// the `Items` table; missing gives the name.
    pub fn display_item_name(&self, name: &str) -> String {
        let key = name.replace([' ', '-'], "_");
        self.stored("Items", &key)
            .map_or_else(|| name.to_owned(), str::to_owned)
    }

    /// `Translator.getMoveableDisplayNameOrNull`: the key is the name with each space and `-` turned into `_` and
    /// each `'` removed.
    pub fn moveable_display_name_or_null(&self, name: &str) -> Option<String> {
        let key: String = name.replace([' ', '-'], "_").replace('\'', "");
        self.stored("Moveables", &key).map(str::to_owned)
    }

    /// `Translator.getMoveableDisplayName`: the same key but with the `'` kept (the oracle finds `Zz Quote's Name`
    /// only through the `OrNull` form); the name as given when there is no text.
    pub fn moveable_display_name(&self, name: &str) -> String {
        let key = name.replace([' ', '-'], "_");
        self.stored("Moveables", &key)
            .map_or_else(|| name.to_owned(), str::to_owned)
    }

    /// `getFluidText`, `getEntityText`, `getMapLabelText`, `getAttributeText`: the stored text, else the key.
    pub fn named_text(&self, table: &str, key: &str) -> String {
        self.stored(table, key)
            .map_or_else(|| key.to_owned(), str::to_owned)
    }

    /// `Translator.getAttributeTextOrNull`.
    pub fn attribute_text_or_null(&self, key: &str) -> Option<String> {
        self.stored("Attributes", key).map(str::to_owned)
    }

    /// `getTextMediaEN`: for keys starting `RM_` the English media text with `<br>` as line breaks, else the key.
    pub fn media_text_english(&self, key: &str) -> String {
        match self.media_english().get(key) {
            Some(text) if key.starts_with("RM_") => {
                text.replace("<br>", "\n").replace("<BR>", "\n")
            }
            _ => key.to_owned(),
        }
    }
}

fn non_empty_or(stored: Option<&str>, fallback: &str) -> String {
    match stored {
        Some(text) if !text.is_empty() => text.to_owned(),
        _ => fallback.to_owned(),
    }
}
