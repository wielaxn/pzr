//! The names of entities and their recipes, which come from the entity's UI skin (spec xui-skins.md K17, K19;
//! entity-components.md N7).

use crate::xui_skins::{EntityStyle, SkinCatalog, SkinTexts};

use super::EntityCatalog;

/// N7: what `getDisplayNameDebug` shows for an entity without a `UiConfig`.
pub const NO_UI_DISPLAY_NAME: &str = "EC_Entity_DisplayName_Default";

/// K19: the entity style a `UiConfig` points at: the named skin (an unknown name gives the default skin) and the
/// named style (an unknown or missing name gives the skin's default entity style).
pub fn entity_style_of<'s>(
    entities: &EntityCatalog,
    skins: &'s SkinCatalog,
    entity_name: &str,
) -> Option<&'s EntityStyle> {
    let ui = entities.get(entity_name)?.ui_config()?;
    let skin = skins.skin_or_default(ui.skin_name.as_deref())?;
    Some(skin.entity_style(ui.entity_style.as_deref()))
}

/// N7: `getDisplayNameDebug` of an entity: its style's display name, translated.
pub fn display_name_debug(
    entities: &EntityCatalog,
    skins: &SkinCatalog,
    texts: &SkinTexts<'_>,
    entity_name: &str,
) -> String {
    entity_style_of(entities, skins, entity_name)
        .and_then(|style| texts.recipe_name(style.display_name.as_deref()))
        .unwrap_or_else(|| NO_UI_DISPLAY_NAME.to_owned())
}

/// K19: `getTranslationName` of an entity recipe. An entity with a `UiConfig` takes its style's display name; one
/// without takes the translation of the recipe name from the recipe table, or the name.
pub fn entity_recipe_name(
    entities: &EntityCatalog,
    skins: &SkinCatalog,
    texts: &SkinTexts<'_>,
    recipe_name: &str,
) -> String {
    match entity_style_of(entities, skins, recipe_name) {
        Some(style) => texts
            .recipe_name(style.display_name.as_deref())
            .unwrap_or_else(|| recipe_name.to_owned()),
        None => texts.recipe_names.text_or_key(recipe_name).to_owned(),
    }
}
