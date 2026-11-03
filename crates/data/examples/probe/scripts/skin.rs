//! UI skin lines (spec xui-skins.md K1 to K18; README `xui_skin`). The skin the engine built is asked for every
//! entity style alias, colour name and style the skin scripts and entity scripts mention; the Lua functions a
//! style names and the textures its icons name do not exist without the shipped Lua and a client, so those
//! answer false.

use pz_data::LoadedScripts;
use pz_data::hashing::in_hash_order;
use pz_data::xui_skins::{ComponentStyle, EntityStyle, Skin, SkinScript, SkinTexts, Style};

use crate::dump::{flag, nested, number, object_text, text};
use crate::json;

use super::{Props, identity_props, line, prop};

const COLORS_CLASS: &str = "zombie.scripting.objects.XuiColorsScript";
const ENTITY_UI_TEXT: &str = "zombie.scripting.objects.XuiSkinScript$EntityUiScript@ADDR";
const STYLE_INFO_TEXT: &str = "zombie.scripting.objects.XuiSkinScript$StyleInfoScript@ADDR";
const NIL: &str = "nil";

pub fn lines(loaded: &LoadedScripts, texts: &SkinTexts<'_>) -> Vec<String> {
    let catalog = &loaded.skins;
    let candidates = Candidates::of(loaded);
    catalog
        .scripts
        .iter()
        .enumerate()
        .map(|(order, script)| {
            let extra = match catalog.skin(&script.identity.name) {
                Some(skin) => skin_extra(skin, &candidates, texts),
                None => vec![prop("noSkin", "true".to_owned())],
            };
            line(
                "xui_skin",
                &script.identity.name,
                order,
                script_props(script),
                extra,
            )
        })
        .collect()
}

/// The names the dump asks every skin about: those in the texts of all skin scripts and the entity styles that
/// entity scripts name.
struct Candidates {
    aliases: Vec<String>,
    colors: Vec<String>,
    /// `Class` for a default style, `Class alias` for a named one.
    styles: Vec<String>,
}

impl Candidates {
    fn of(loaded: &LoadedScripts) -> Candidates {
        let scripts = &loaded.skins.scripts;
        let mut aliases: Vec<String> = scripts
            .iter()
            .flat_map(|s| s.entities.iter().map(|(alias, _)| alias.clone()))
            .collect();
        for entity in &loaded.entities.entities {
            aliases.extend(entity.ui_config().and_then(|c| c.entity_style.clone()));
        }
        let colors = scripts
            .iter()
            .flat_map(|s| s.colors.iter().map(|(name, _)| name.clone()))
            .filter(|name| name.starts_with("C_"))
            .collect();
        let mut styles = Vec::new();
        for class in scripts.iter().flat_map(|s| s.styles.iter()) {
            if class.has_default_block {
                styles.push(class.class.clone());
            }
            styles.extend(
                class
                    .named
                    .iter()
                    .map(|(alias, _)| format!("{} {alias}", class.class)),
            );
        }
        Candidates {
            aliases: sorted_unique(aliases),
            colors: sorted_unique(colors),
            styles: sorted_unique(styles),
        }
    }
}

fn sorted_unique(mut names: Vec<String>) -> Vec<String> {
    names.sort();
    names.dedup();
    names
}

/// The getters of the skin script object.
fn script_props(script: &SkinScript) -> Props {
    let mut props = identity_props(&script.identity, "XuiSkin");
    let imports: Vec<String> = script.imports.iter().map(|i| text(i)).collect();
    props.push(prop("getImports", json::array(&imports)));
    props.push(prop(
        "getDefaultEntityUiScript",
        object_text(ENTITY_UI_TEXT),
    ));
    let aliases: Vec<String> = script
        .entities
        .iter()
        .map(|(alias, _)| alias.clone())
        .collect();
    props.push(prop(
        "getEntityUiScriptMap",
        map_text(&aliases, |_| ENTITY_UI_TEXT.to_owned()),
    ));
    let classes: Vec<String> = script.styles.iter().map(|c| c.class.clone()).collect();
    props.push(prop(
        "getStyleInfoMap",
        map_text(&classes, |_| STYLE_INFO_TEXT.to_owned()),
    ));
    props.push(prop("getColorsScript", colors_script(script)));
    props
}

/// A hash map printed as the platform prints it: `{key=value, ...}` in the table's bucket order.
fn map_text(keys: &[String], value: impl Fn(&str) -> String) -> String {
    let order = in_hash_order(keys);
    let entries: Vec<String> = order
        .iter()
        .map(|&i| format!("{}={}", keys[i], value(&keys[i])))
        .collect();
    object_text(&format!("{{{}}}", entries.join(", ")))
}

fn colors_script(script: &SkinScript) -> String {
    let names: Vec<String> = script.colors.iter().map(|(name, _)| name.clone()).collect();
    let color_of = |name: &str| {
        script
            .colors
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, c)| c.map_text())
            .unwrap_or_default()
    };
    let props = vec![
        prop("getColorMap", map_text(&names, color_of)),
        prop("getLoadedScriptBodyCount", number(0.0)),
        prop("getObsolete", flag(false)),
        prop("getScriptObjectType", object_text("XuiColor")),
        prop("getScriptVersion", number(-1.0)),
        prop("isDebugOnly", flag(false)),
        prop("isEnabled", flag(true)),
    ];
    nested(COLORS_CLASS, props)
}

fn skin_extra(skin: &Skin, candidates: &Candidates, texts: &SkinTexts<'_>) -> Props {
    let mut styles = vec![(
        "".to_owned(),
        entity_style_json(skin.entity_style(None), texts),
    )];
    for alias in &candidates.aliases {
        styles.push((
            alias.clone(),
            entity_style_json(skin.entity_style(Some(alias)), texts),
        ));
    }
    let colors: Props = candidates
        .colors
        .iter()
        .map(|name| (name.clone(), json::string(&color_text(skin, name))))
        .collect();
    let variables: Props = candidates
        .styles
        .iter()
        .filter_map(|key| style_of(skin, key).map(|style| (key.clone(), style_json(skin, style))))
        .collect();
    vec![
        prop("entityStyles", json::object(&styles)),
        prop("colors", json::object(&colors)),
        prop("styles", json::object(&variables)),
    ]
}

fn color_text(skin: &Skin, name: &str) -> String {
    match skin.color(name) {
        Some(c) => format!("{:.4} {:.4} {:.4} {:.4}", c.r, c.g, c.b, c.a),
        None => NIL.to_owned(),
    }
}

fn style_of<'s>(skin: &'s Skin, key: &str) -> Option<&'s Style> {
    match key.split_once(' ') {
        Some((class, alias)) => skin.named_style_of(class, alias),
        None => skin.default_style(key),
    }
}

/// `"<Type>|<isValueSet>|<getValueString>"` of each variable, in the style's own order.
fn style_json(skin: &Skin, style: &Style) -> String {
    let fields: Props = style
        .variables
        .iter()
        .map(|v| {
            let shown = format!("{}|true|{}", v.var_type.name(), skin.value_string(v));
            (v.name.clone(), json::string(&shown))
        })
        .collect();
    json::object(&fields)
}

fn entity_style_json(style: &EntityStyle, texts: &SkinTexts<'_>) -> String {
    let shown = |value: Option<String>| json::string(&value.unwrap_or_else(|| NIL.to_owned()));
    let plain = |value: &Option<String>| shown(value.clone());
    let components: Props = style
        .components
        .iter()
        .map(|(name, component)| (name.clone(), component_json(component, texts)))
        .collect();
    let fields: Props = vec![
        prop("window", plain(&style.window_class)),
        prop("style", plain(&style.xui_style)),
        prop(
            "displayName",
            shown(texts.entity_name(style.display_name.as_deref())),
        ),
        prop(
            "description",
            shown(style.description.as_deref().map(|d| texts.translate(d))),
        ),
        prop(
            "buildDescription",
            shown(
                style
                    .build_description
                    .as_deref()
                    .map(|d| texts.translate(d)),
            ),
        ),
        prop("canOpen", json::string("false")),
        prop("open", json::string("false")),
        prop("icon", json::string("false")),
        prop("components", json::object(&components)),
    ];
    json::object(&fields)
}

fn component_json(component: &ComponentStyle, texts: &SkinTexts<'_>) -> String {
    let optional = |value: &Option<String>| json::string(value.as_deref().unwrap_or(NIL));
    // K6: only the entity's own display name goes through the recipe-name lookup.
    let name = component
        .display_name
        .as_deref()
        .map(|d| texts.translate(d));
    let fields: Props = vec![
        prop("panel", optional(&component.panel)),
        prop("style", optional(&component.style)),
        prop("enabled", component.enabled.to_string()),
        prop("order", component.order.to_string()),
        prop("displayName", json::string(name.as_deref().unwrap_or(NIL))),
        prop("icon", json::string("false")),
    ];
    json::object(&fields)
}
