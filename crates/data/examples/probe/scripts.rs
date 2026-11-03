//! Probe `scripts`: the engine's dump of evolved recipes, fixings, timed actions, models and sounds for harness
//! `data_scripts` (format: `tools/parity/data_scripts/README.md`).
//!
//! Each line is `{"kind":..., "name":..., "order":n, "props":{getter: encoded value}, "extra":{...}}`. Values come
//! from the `pz_data` readers; this probe only names them with their Lua getters and encodes them.

mod character;
mod entity;
mod evolved;
mod fixing;
mod model;
mod ragdoll;
mod skin;
mod small_kind;
mod sound;
mod timed_action;
mod vehicle;
mod vehicle_text;

use pz_data::load_world;
use pz_data::script::Identity;
use pz_data::script::script_sources;
use pz_data::tables::{
    ENTITY_NAME_TABLE_PATH, RECIPE_NAME_TABLE_PATH, TranslationTable, UI_TEXT_TABLE_PATH,
};
use pz_data::xui_skins::SkinTexts;

use crate::dump::{flag, number, object_text, read_install_text, text, write_lines};
use crate::{json, options};

/// Where the dump goes unless `--out` is given (harness `scenario.toml`, `[engine] output`).
const DEFAULT_OUTPUT: &str = ".local/engine/scripts_dump.jsonl";

pub type Props = Vec<(String, String)>;

pub fn run(args: &[String]) -> Result<(), String> {
    let options = options::parse(args, DEFAULT_OUTPUT, &[])?;
    let recipe_names = TranslationTable::from_json(&read_install_text(
        &options.install,
        RECIPE_NAME_TABLE_PATH,
    )?);
    let ui_texts =
        TranslationTable::from_json(&read_install_text(&options.install, UI_TEXT_TABLE_PATH)?);
    let entity_texts = TranslationTable::from_json(&read_install_text(
        &options.install,
        ENTITY_NAME_TABLE_PATH,
    )?);
    let skin_texts = SkinTexts {
        recipe_names: &recipe_names,
        entity_texts: &entity_texts,
    };
    let loaded =
        load_world(&script_sources(&options.install, &options.mods)).map_err(|e| e.to_string())?;
    let problems = [
        &loaded.evolved_recipes.problems,
        &loaded.fixings.problems,
        &loaded.timed_actions.problems,
        &loaded.models.problems,
        &loaded.sounds.problems,
        &loaded.vehicles.problems,
        &loaded.characters.problems,
        &loaded.small_kinds.problems,
        &loaded.ragdolls.problems,
        &loaded.hit_reactions.problems,
        &loaded.skins.problems,
        &loaded.entities.problems,
        &loaded.unused_kinds.problems,
    ];
    for problem in problems.into_iter().flatten() {
        eprintln!("load problem: {problem:?}");
    }
    let mut lines = evolved::lines(&loaded, &recipe_names);
    lines.extend(fixing::lines(&loaded));
    lines.extend(timed_action::lines(&loaded));
    lines.extend(model::lines(&loaded));
    lines.extend(sound::lines(&loaded));
    lines.extend(vehicle::lines(&loaded));
    lines.extend(character::lines(&loaded, &ui_texts));
    lines.extend(small_kind::lines(&loaded));
    lines.extend(ragdoll::lines(&loaded));
    lines.extend(skin::lines(&loaded, &skin_texts));
    lines.extend(entity::lines(&loaded, &skin_texts));
    write_lines(&options.output, lines.iter().map(String::as_str))?;
    eprintln!(
        "probe scripts: {} lines written to {}",
        lines.len(),
        options.output.display()
    );
    Ok(())
}

pub fn prop(name: &str, value: String) -> (String, String) {
    (name.to_owned(), value)
}

/// One dump line; `order` is the zero-based position in the game's list.
pub fn line(kind: &str, name: &str, order: usize, mut props: Props, extra: Props) -> String {
    props.sort();
    let mut fields = vec![
        ("kind".to_owned(), json::string(kind)),
        ("name".to_owned(), json::string(name)),
        ("order".to_owned(), (order + 1).to_string()),
        ("props".to_owned(), json::object(&props)),
    ];
    if !extra.is_empty() {
        fields.push(("extra".to_owned(), json::object(&extra)));
    }
    json::object(&fields)
}

/// The getters every script object has.
pub fn identity_props(identity: &Identity, object_type: &str) -> Props {
    vec![
        prop(
            "getLoadedScriptBodyCount",
            number(f64::from(identity.loaded_body_count())),
        ),
        prop("getObsolete", flag(false)),
        prop("getScriptObjectFullType", text(&identity.full_name())),
        prop("getScriptObjectName", text(&identity.name)),
        prop("getScriptObjectType", object_text(object_type)),
        prop("getScriptVersion", number(identity.script_version() as f64)),
        prop("isDebugOnly", flag(false)),
        prop("isEnabled", flag(true)),
    ]
}

/// A getter that shows nothing when the value is unset.
pub fn optional_text(name: &str, value: Option<&str>) -> Option<(String, String)> {
    value.map(|v| prop(name, text(v)))
}

/// A float shown with seven decimals; a negative zero without its sign (models.md M10, sounds.md V2).
pub fn seven_decimals(value: f32) -> String {
    if value == 0.0 {
        return format!("{:.7}", 0.0);
    }
    format!("{:.7}", f64::from(value))
}
