//! Probe `fluids`: the engine's fluid and energy dump for harness `data_fluids` (format:
//! `tools/parity/data_fluids/README.md`; values: spec `spec/data/fluids.md` "Values").

use pz_data::fluids::{
    BlendFilter, EnergyDefinition, FLUID_CATEGORIES, FLUID_PROPERTY_KEYS, FluidDefinition,
    POISON_EFFECTS, Rgb,
};
use pz_data::load_world;
use pz_data::script::Identity;
use pz_data::script::script_sources;
use pz_data::tables::{ENTITY_NAME_TABLE_PATH, FLUID_NAME_TABLE_PATH, TranslationTable};

use crate::dump::{
    flag, float_text, nested, number, object_text, read_install_text, text, write_lines,
};
use crate::{json, options};

/// Where the dump goes unless `--out` is given (harness `scenario.toml`, `[engine] output`).
const DEFAULT_OUTPUT: &str = ".local/engine/fluids_dump.jsonl";
/// F3: the display name of a fluid without a `DisplayName` key.
const DEFAULT_FLUID_DISPLAY_NAME: &str = "Fluid";
/// F6: the four properties shown divided by 100, and the one shown as its integer part.
const PROPERTIES_SHOWN_PER_HUNDRED: [&str; 4] = [
    "fatigueChange",
    "hungerChange",
    "stressChange",
    "thirstChange",
];
const PROPERTY_SHOWN_AS_INTEGER: &str = "foodSicknessChange";
const PER_HUNDRED: f32 = 100.0;
/// F8: the poison value is this many times the effect level.
const POISON_PER_LEVEL: f32 = 7.0;
/// Type of a fluid or energy whose name is not built in (F2, E1).
const MODDED_TYPE: &str = "Modded";

/// Text forms Lua shows for these objects; spec fluids.md "Values" says to take them from the golden.
const FILTER_SCRIPT_CLASS: &str = "zombie.scripting.objects.FluidFilterScript";
const POISON_INFO_CLASS: &str = "zombie.entity.components.fluids.PoisonInfo";
const PROPERTIES_CLASS: &str = "zombie.entity.components.fluids.SealedFluidProperties";
const FLUID_INSTANCE_TEXT: &str = "zombie.entity.components.fluids.FluidInstance@ADDR";

type Props = Vec<(String, String)>;

struct Names {
    fluids: TranslationTable,
    energies: TranslationTable,
}

pub fn run(args: &[String]) -> Result<(), String> {
    let options = options::parse(args, DEFAULT_OUTPUT, &[])?;
    let names = Names {
        fluids: TranslationTable::from_json(&read_install_text(
            &options.install,
            FLUID_NAME_TABLE_PATH,
        )?),
        energies: TranslationTable::from_json(&read_install_text(
            &options.install,
            ENTITY_NAME_TABLE_PATH,
        )?),
    };
    let loaded =
        load_world(&script_sources(&options.install, &options.mods)).map_err(|e| e.to_string())?;
    for problem in &loaded.fluids.problems {
        eprintln!("load problem: {problem:?}");
    }
    let mut lines = Vec::new();
    for (order, fluid) in loaded.fluids.fluids.iter().enumerate() {
        lines.push(line(
            "fluid_script",
            &fluid.identity.name,
            order,
            fluid_script_props(fluid, &names),
        ));
        lines.push(line(
            "fluid",
            &fluid.identity.name,
            order,
            fluid_object_props(fluid, &names),
        ));
    }
    for (order, energy) in loaded.fluids.energies.iter().enumerate() {
        lines.push(line(
            "energy_script",
            &energy.identity.name,
            order,
            energy_props(energy, &names),
        ));
    }
    write_lines(&options.output, lines.iter().map(String::as_str))?;
    eprintln!(
        "probe fluids: {} lines written to {}",
        lines.len(),
        options.output.display()
    );
    Ok(())
}

fn line(kind: &str, name: &str, order: usize, mut props: Props) -> String {
    props.sort();
    json::object(&[
        ("kind".to_owned(), json::string(kind)),
        ("name".to_owned(), json::string(name)),
        ("order".to_owned(), (order + 1).to_string()),
        ("props".to_owned(), json::object(&props)),
    ])
}

fn prop(name: &str, value: String) -> (String, String) {
    (name.to_owned(), value)
}

/// `Color (r,g,b,1.0)` (Values).
pub fn colour_text(colour: Rgb) -> String {
    let [r, g, b] = colour.0;
    format!(
        "Color ({},{},{},1.0)",
        float_text(r),
        float_text(g),
        float_text(b)
    )
}

fn categories_text(categories: &[usize]) -> String {
    let names: Vec<&str> = categories.iter().map(|&i| FLUID_CATEGORIES[i]).collect();
    format!("[{}]", names.join(", "))
}

fn display_name(fluid: &FluidDefinition, names: &Names) -> String {
    match &fluid.display_name_key {
        Some(key) => names.fluids.text_or_key(key).to_owned(),
        None => DEFAULT_FLUID_DISPLAY_NAME.to_owned(),
    }
}

/// F12 and the constants of every definition.
fn identity_props(identity: &Identity, object_type: &str) -> Props {
    vec![
        prop("getExistsAsVanilla", flag(identity.exists_as_vanilla())),
        prop(
            "getLoadedScriptBodyCount",
            number(f64::from(identity.loaded_body_count())),
        ),
        prop("getModID", text(identity.source_id())),
        prop("getObsolete", flag(false)),
        prop("getScriptObjectFullType", text(&identity.full_name())),
        prop("getScriptObjectName", text(&identity.name)),
        prop("getScriptObjectType", object_text(object_type)),
        prop("getScriptVersion", number(identity.script_version() as f64)),
        prop("isDebugOnly", flag(false)),
        prop("isEnabled", flag(true)),
        prop("isVanilla", flag(identity.is_vanilla())),
    ]
}

fn type_props(built_in: Option<&str>, name: &str, getter: &str, always_string: bool) -> Props {
    let mut props = vec![prop(getter, object_text(built_in.unwrap_or(MODDED_TYPE)))];
    if built_in.is_none() || always_string {
        props.push(prop(
            &format!("{getter}String"),
            text(built_in.unwrap_or(name)),
        ));
    }
    props
}

fn fluid_script_props(fluid: &FluidDefinition, names: &Names) -> Props {
    let mut props = identity_props(&fluid.identity, "FluidDefinition");
    props.extend(type_props(
        fluid.built_in_type(),
        &fluid.identity.name,
        "getFluidType",
        false,
    ));
    props.push(prop("getDisplayName", text(&display_name(fluid, names))));
    props.push(prop(
        "getColor",
        object_text(&colour_text(fluid.shown_colour())),
    ));
    props.push(prop(
        "getCategories",
        object_text(&categories_text(&fluid.categories)),
    ));
    props.extend(property_values(fluid));
    props.push(prop("hasPropertiesSet", flag(fluid.has_properties())));
    props.push(prop(
        "getPoisonMaxEffect",
        object_text(POISON_EFFECTS[fluid.poison_effect].0),
    ));
    props.push(prop(
        "getPoisonMinAmount",
        number(f64::from(fluid.poison_min_amount)),
    ));
    props.push(prop(
        "getPoisonDiluteRatio",
        number(f64::from(fluid.poison_dilute_ratio)),
    ));
    if let Some(filter) = &fluid.blend_whitelist {
        props.push(prop("getBlendWhitelist", filter_script(filter)));
    }
    if let Some(filter) = &fluid.blend_blacklist {
        props.push(prop("getBlendBlackList", filter_script(filter)));
    }
    props
}

/// F6: the 14 property getters with their shown values.
fn property_values(fluid: &FluidDefinition) -> Props {
    FLUID_PROPERTY_KEYS
        .iter()
        .zip(fluid.properties)
        .map(|(key, value)| {
            let shown = if PROPERTIES_SHOWN_PER_HUNDRED.contains(key) {
                value / PER_HUNDRED
            } else if *key == PROPERTY_SHOWN_AS_INTEGER {
                value.trunc()
            } else {
                value
            };
            (property_getter(key), number(f64::from(shown)))
        })
        .collect()
}

/// `fatigueChange` is read by `getFatigueChange`.
fn property_getter(key: &str) -> String {
    let mut chars = key.chars();
    let first = chars
        .next()
        .map(|c| c.to_ascii_uppercase())
        .unwrap_or_default();
    format!("get{first}{}", chars.as_str())
}

/// F9 and Values: the filter object of a blend list.
fn filter_script(filter: &BlendFilter) -> String {
    let props = vec![
        prop("getFilter", object_text(&filter.display_text())),
        prop("getLoadedScriptBodyCount", number(0.0)),
        prop("getObsolete", flag(false)),
        prop("getScriptObjectType", object_text("FluidFilter")),
        prop("getScriptVersion", number(-1.0)),
        prop("isDebugOnly", flag(false)),
        prop("isEnabled", flag(true)),
        prop("isSingleFluid", flag(false)),
    ];
    nested(FILTER_SCRIPT_CLASS, props)
}

fn fluid_object_props(fluid: &FluidDefinition, names: &Names) -> Props {
    let shown_name = display_name(fluid, names);
    let mut props = type_props(
        fluid.built_in_type(),
        &fluid.identity.name,
        "getFluidType",
        true,
    );
    props.extend([
        prop("getDisplayName", text(&shown_name)),
        prop("getTranslatedName", text(&shown_name)),
        prop("getTranslatedNameLower", text(&shown_name.to_lowercase())),
        prop("getColor", object_text(&colour_text(fluid.shown_colour()))),
        prop(
            "getCategories",
            object_text(&categories_text(&fluid.categories)),
        ),
        prop(
            "getScript",
            object_text(&format!("Script:{}", fluid.identity.full_name())),
        ),
        prop("isVanilla", flag(fluid.identity.is_vanilla())),
        prop("isPoisonous", flag(fluid.poison_effect != 0)),
        prop("getInstance", object_text(FLUID_INSTANCE_TEXT)),
    ]);
    if fluid.poison_effect != 0 {
        let info = vec![prop(
            "getFluid",
            object_text(&format!("Fluid:{}", fluid.identity.name)),
        )];
        props.push(prop("getPoisonInfo", nested(POISON_INFO_CLASS, info)));
    }
    if fluid.has_properties() {
        props.push(prop(
            "getProperties",
            nested(PROPERTIES_CLASS, fluid_properties_object(fluid)),
        ));
    }
    props
}

fn fluid_properties_object(fluid: &FluidDefinition) -> Props {
    let level = POISON_EFFECTS[fluid.poison_effect].1 as f32;
    let mut props = property_values(fluid);
    props.push(prop(
        "getPoison",
        number(f64::from(POISON_PER_LEVEL * level)),
    ));
    props.push(prop("hasProperties", flag(true)));
    props
}

fn energy_props(energy: &EnergyDefinition, names: &Names) -> Props {
    let mut props = identity_props(&energy.identity, "EnergyDefinition");
    props.extend(type_props(
        energy.built_in_type(),
        &energy.identity.name,
        "getEnergyType",
        false,
    ));
    if let Some(key) = &energy.display_name_key {
        props.push(prop(
            "getDisplayName",
            text(names.energies.text_or_key(key)),
        ));
    }
    props.push(prop("getColor", object_text(&colour_text(energy.colour))));
    props
}
