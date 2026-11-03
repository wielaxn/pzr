//! Probe `recipes`: the engine's craft recipe dump for harness `data_recipes` (format:
//! `tools/parity/data_recipes/README.md`; values: spec `spec/data/craft-recipes.md` R1 to R9, U1 to U7).

mod lines;

use std::collections::HashMap;
use std::path::Path;

use pz_data::entities::entity_recipe_name;
use pz_data::recipes::view::{
    LineContext, can_always_be_researched, can_be_researched, highest_required_skill,
    highest_skill_requirement, research_skill_level,
};
use pz_data::recipes::{CraftRecipe, InputLine, SkillLevel, perks};
use pz_data::script::BASE_GAME_SOURCE_ID;
use pz_data::script::script_sources;
use pz_data::tables::{
    ENTITY_NAME_TABLE_PATH, INTERFACE_TEXT_TABLE_PATH, RECIPE_NAME_TABLE_PATH, TranslationTable,
};
use pz_data::xui_skins::SkinTexts;
use pz_data::{LoadedScripts, load_world};

use crate::dump::{flag, nested, number, object_text, read_install_text, text, write_lines};
use crate::{json, options};

/// Where the dump goes unless `--out` is given (harness `scenario.toml`, `[engine] output`).
const DEFAULT_OUTPUT: &str = ".local/engine/recipes_dump.jsonl";
/// R1: the source name of the base game.
const BASE_GAME_NAME: &str = "Project Zomboid";
/// P2: the category of a recipe without one.
const DEFAULT_CATEGORY: &str = "Miscellaneous";
const SMITHING_PERK: &str = "Blacksmith";
const SMITHING_CATEGORY: &str = "Blacksmithing";
/// Mod information file and its name line (R1 `getModName`).
const MOD_INFO_FILES: [&str; 2] = ["42/mod.info", "common/mod.info"];
const MOD_INFO_NAME_KEY: &str = "name";
/// Text forms Lua shows for these objects (taken from the golden, as the harness README says).
const OVERLAY_MAPPER_TEXT: &str = "zombie.entity.components.crafting.recipe.OverlayMapper@ADDR";
const TAG_BITS_CLASS: &str = "zombie.entity.util.BitSet";

/// R3: recipe tags and the getters that test them.
const TAG_GETTERS: [(&str, &str); 6] = [
    ("isInHandCraftCraft", "InHandCraft"),
    ("isAnySurfaceCraft", "AnySurfaceCraft"),
    ("canBeDoneInDark", "CanBeDoneInDark"),
    ("isCanBeDoneFromFloor", "CanBeDoneFromFloor"),
    ("isAutoRotate", "AutoRotate"),
    ("cannotBeResearched", "CannotBeResearched"),
];

/// Constants of every recipe in this build ("Recipe values").
const CONSTANT_FLAGS: [(&str, bool); 9] = [
    ("isShapeless", true),
    ("isConsumeOnFinish", false),
    ("isRequiresPlayer", false),
    ("hasOnTickInputs", false),
    ("hasOnTickOutputs", false),
    ("getObsolete", false),
    ("isEnabled", true),
    ("isDebugOnly", false),
    ("isResearchAll", false),
];

type Props = Vec<(String, String)>;

struct Inputs {
    recipe_names: TranslationTable,
    interface_texts: TranslationTable,
    /// `Entity.json`, for the names of entity recipes (xui-skins K19).
    entity_texts: TranslationTable,
    mod_names: HashMap<String, String>,
}

pub fn run(args: &[String]) -> Result<(), String> {
    let options = options::parse(args, DEFAULT_OUTPUT, &[])?;
    let inputs = Inputs {
        recipe_names: TranslationTable::from_json(&read_install_text(
            &options.install,
            RECIPE_NAME_TABLE_PATH,
        )?),
        interface_texts: TranslationTable::from_json(&read_install_text(
            &options.install,
            INTERFACE_TEXT_TABLE_PATH,
        )?),
        entity_texts: TranslationTable::from_json(&read_install_text(
            &options.install,
            ENTITY_NAME_TABLE_PATH,
        )?),
        mod_names: mod_names(args),
    };
    let mut loaded =
        load_world(&script_sources(&options.install, &options.mods)).map_err(|e| e.to_string())?;
    for problem in &loaded.recipes.problems {
        eprintln!("load problem: {problem:?}");
    }
    let mut lines = recipe_lines(&loaded, &inputs);
    lines.extend(item_lines(&mut loaded));
    write_lines(&options.output, lines.iter().map(String::as_str))?;
    eprintln!(
        "probe recipes: {} lines written to {}",
        lines.len(),
        options.output.display()
    );
    Ok(())
}

/// The `name` line of each `--mod ID=FOLDER` mod's `mod.info`.
fn mod_names(args: &[String]) -> HashMap<String, String> {
    let mut names = HashMap::new();
    for pair in args.windows(2).filter(|w| w[0] == "--mod") {
        let Some((id, folder)) = pair[1].split_once('=') else {
            continue;
        };
        let info = MOD_INFO_FILES
            .iter()
            .find_map(|f| std::fs::read_to_string(Path::new(folder).join(f)).ok());
        let name = info.as_deref().and_then(|text| {
            text.lines()
                .filter_map(|l| l.split_once('='))
                .find(|(k, _)| k.trim() == MOD_INFO_NAME_KEY)
                .map(|(_, v)| v.trim().to_owned())
        });
        names.insert(id.to_owned(), name.unwrap_or_else(|| id.to_owned()));
    }
    names
}

fn recipe_lines(loaded: &LoadedScripts, inputs: &Inputs) -> Vec<String> {
    let context = loaded.line_context();
    let tagged = [
        ("craftRecipe", &loaded.recipes.craft_recipes),
        ("entity", &loaded.recipes.entity_recipes),
    ];
    let mut lines = Vec::new();
    for (source, recipes) in tagged {
        for (order, recipe) in recipes.iter().enumerate() {
            let mut props = recipe_props(recipe, loaded, inputs, &context);
            props.sort();
            lines.push(json::object(&[
                ("kind".to_owned(), json::string("recipe")),
                ("source".to_owned(), json::string(source)),
                (
                    "full".to_owned(),
                    json::string(&recipe.identity.full_name()),
                ),
                ("name".to_owned(), json::string(&recipe.identity.name)),
                ("order".to_owned(), (order + 1).to_string()),
                ("props".to_owned(), json::object(&props)),
                ("extra".to_owned(), json::object(&extra_fields(recipe))),
            ]));
        }
    }
    lines
}

/// U6 needs the read order: the dump reads every item in ascending full type order.
fn item_lines(loaded: &mut LoadedScripts) -> Vec<String> {
    let mut order: Vec<String> = loaded
        .items
        .catalog
        .all()
        .iter()
        .map(|i| i.full_type())
        .collect();
    order.sort();
    loaded.read_recipe_values_in_order(&order);
    order
        .iter()
        .filter_map(|full| loaded.items.catalog.get(full))
        .map(|item| {
            let values = item.recipe_values();
            let props = crate::dump::recipe_value_props(
                &values.researchable,
                &values.used_in,
                values.product,
                values.used_in_build,
            );
            json::object(&[
                ("kind".to_owned(), json::string("item")),
                ("full".to_owned(), json::string(&item.full_type())),
                ("props".to_owned(), json::object(&props)),
            ])
        })
        .collect()
}

fn prop(name: &str, value: String) -> (String, String) {
    (name.to_owned(), value)
}

fn recipe_props(
    recipe: &CraftRecipe,
    loaded: &LoadedScripts,
    inputs: &Inputs,
    context: &LineContext<'_>,
) -> Props {
    let mut props = identity_props(recipe, loaded, inputs);
    props.extend(key_props(recipe, loaded, inputs));
    props.extend(skill_props(recipe, inputs));
    props.extend(line_props(recipe, context));
    props.extend(
        TAG_GETTERS
            .iter()
            .map(|(getter, tag)| prop(getter, flag(recipe.has_tag(tag)))),
    );
    props.extend(
        CONSTANT_FLAGS
            .iter()
            .map(|(getter, value)| prop(getter, flag(*value))),
    );
    props.extend([
        prop(
            "isBuildableRecipe",
            flag(recipe.has_tag(pz_data::recipes::ENTITY_RECIPE_TAG)),
        ),
        prop("canBeResearched", flag(can_be_researched(recipe))),
        prop(
            "canAlwaysBeResearched",
            flag(can_always_be_researched(recipe)),
        ),
        prop(
            "getResearchSkillLevel",
            number(f64::from(research_skill_level(recipe))),
        ),
    ]);
    props
}

/// R1, M3, N3.
fn identity_props(recipe: &CraftRecipe, loaded: &LoadedScripts, inputs: &Inputs) -> Props {
    let id = &recipe.identity;
    let (source, body_count, version, exists) = if recipe.from_entity {
        let source = loaded.recipes.last_source_id.clone();
        let vanilla = source == BASE_GAME_SOURCE_ID;
        (source, 0, -1.0, vanilla)
    } else {
        (
            id.source_id().to_owned(),
            id.loaded_body_count(),
            id.script_version() as f64,
            id.exists_as_vanilla(),
        )
    };
    let vanilla = source == BASE_GAME_SOURCE_ID;
    let mod_name = if vanilla {
        BASE_GAME_NAME.to_owned()
    } else {
        inputs
            .mod_names
            .get(&source)
            .cloned()
            .unwrap_or_else(|| source.clone())
    };
    let bits = vec![prop("isEmpty", flag(recipe.from_entity))];
    vec![
        prop("getName", text(&id.name)),
        prop("getScriptObjectName", text(&id.name)),
        prop("getScriptObjectFullType", text(&id.full_name())),
        prop("getScriptObjectType", object_text("CraftRecipe")),
        prop("getModID", text(&source)),
        prop("getModName", text(&mod_name)),
        prop("isVanilla", flag(vanilla)),
        prop("getExistsAsVanilla", flag(exists)),
        prop("getLoadedScriptBodyCount", number(f64::from(body_count))),
        prop("getScriptVersion", number(version)),
        prop("getTagBits", nested(TAG_BITS_CLASS, bits)),
    ]
}

/// R2, R9.
fn key_props(recipe: &CraftRecipe, loaded: &LoadedScripts, inputs: &Inputs) -> Props {
    let tags: Vec<String> = recipe.tags.iter().map(|t| text(t)).collect();
    let mut props = vec![
        prop("getTime", number(f64::from(recipe.time))),
        prop(
            "getCategory",
            text(recipe.category.as_deref().unwrap_or(DEFAULT_CATEGORY)),
        ),
        prop("getTags", json::array(&tags)),
        prop("getModTags", json::array(&tags)),
        prop("isAllowBatchCraft", flag(recipe.allow_batch_craft)),
        prop("isCanWalk", flag(recipe.can_walk)),
        prop("getOverlayMapper", object_text(OVERLAY_MAPPER_TEXT)),
    ];
    let optional = [
        ("getTooltip", recipe.tooltip.as_deref()),
        ("getIconName", recipe.icon.as_deref()),
        ("getMetaRecipe", recipe.meta_recipe.as_deref()),
        ("getOnAddToMenu", recipe.on_add_to_menu.as_deref()),
        ("getAnimation", recipe.animation.as_deref()),
    ];
    props.extend(
        optional
            .iter()
            .filter_map(|(g, v)| v.map(|v| prop(g, text(v)))),
    );
    if let Some(group) = recipe.recipe_group {
        props.push(prop("getRecipeGroup", object_text(group)));
    }
    if let Some(action) = timed_action(recipe, loaded) {
        props.push(prop(
            "getTimedActionScript",
            object_text(&format!("Script:{action}")),
        ));
    }
    let name = if recipe.from_entity {
        let texts = SkinTexts {
            recipe_names: &inputs.recipe_names,
            entity_texts: &inputs.entity_texts,
        };
        entity_recipe_name(
            &loaded.entities,
            &loaded.skins,
            &texts,
            &recipe.identity.name,
        )
    } else {
        inputs
            .recipe_names
            .text_or_key(&recipe.identity.name)
            .to_owned()
    };
    props.push(prop("getTranslationName", text(&name)));
    props
}

/// R2: the timed action, looked up like an item name (`Base` for an unqualified name).
fn timed_action(recipe: &CraftRecipe, loaded: &LoadedScripts) -> Option<String> {
    let name = recipe.timed_action.as_deref()?;
    let actions = &loaded.recipes.timed_actions;
    if actions.contains(name) {
        return Some(name.to_owned());
    }
    let qualified = format!("Base.{name}");
    actions.contains(&qualified).then_some(qualified)
}

/// R6, R7.
fn skill_props(recipe: &CraftRecipe, inputs: &Inputs) -> Props {
    let count =
        |list: &Option<Vec<SkillLevel>>| number(list.as_ref().map_or(0.0, |l| l.len() as f64));
    let mut props = vec![
        prop("getRequiredSkillCount", count(&recipe.skill_required)),
        prop("getXPAwardCount", count(&recipe.xp_award)),
        prop("getAutoLearnAnySkillCount", count(&recipe.auto_learn_any)),
        prop("getAutoLearnAllSkillCount", count(&recipe.auto_learn_all)),
        prop(
            "getRequiredSkills",
            skill_texts(recipe.skill_required.as_deref().unwrap_or(&[]), inputs),
        ),
        prop(
            "getHighestSkillRequirement",
            number(f64::from(highest_skill_requirement(recipe))),
        ),
        prop("isSmithing", flag(is_smithing(recipe))),
    ];
    if let Some(list) = &recipe.auto_learn_any {
        props.push(prop("getAutoLearnAnySkills", skill_texts(list, inputs)));
    }
    if let Some(list) = &recipe.auto_learn_all {
        props.push(prop("getAutoLearnAllSkills", skill_texts(list, inputs)));
    }
    if let Some(skill) = highest_required_skill(recipe) {
        props.push(prop(
            "getHighestPerkRequirement",
            object_text(&format!("Perk:{}", perks()[skill.perk].id)),
        ));
    }
    props
}

fn skill_texts(list: &[SkillLevel], inputs: &Inputs) -> String {
    let texts: Vec<String> = list
        .iter()
        .map(|s| {
            let perk = &perks()[s.perk];
            text(&format!(
                "{} {}",
                inputs.interface_texts.text_or_key(&perk.name_key),
                s.level
            ))
        })
        .collect();
    json::array(&texts)
}

fn is_smithing(recipe: &CraftRecipe) -> bool {
    let names_smithing = |list: &Option<Vec<SkillLevel>>| {
        list.iter()
            .flatten()
            .any(|s| perks()[s.perk].id == SMITHING_PERK)
    };
    names_smithing(&recipe.skill_required)
        || names_smithing(&recipe.xp_award)
        || recipe.category.as_deref() == Some(SMITHING_CATEGORY)
}

/// R8.
fn line_props(recipe: &CraftRecipe, context: &LineContext<'_>) -> Props {
    let inputs: Vec<String> = recipe
        .inputs
        .iter()
        .map(|l| lines::input_line(recipe, l, context, false))
        .collect();
    let outputs: Vec<String> = recipe
        .outputs
        .iter()
        .map(|l| lines::output_line(recipe, l, context))
        .collect();
    let mut props = vec![
        prop("getInputCount", number(inputs.len() as f64)),
        prop("getOutputCount", number(outputs.len() as f64)),
        prop("getInputs", json::array(&inputs)),
        prop("getOutputs", json::array(&outputs)),
    ];
    let first_with = |flag_name: &str| {
        recipe
            .inputs
            .iter()
            .find(|l: &&InputLine| l.has_flag(flag_name))
    };
    let tools = ["ToolLeft", "ToolRight"];
    props.push(prop(
        "isUsesTools",
        flag(tools.iter().any(|t| first_with(t).is_some())),
    ));
    for (getter, flag_name) in [
        ("getProp1", "Prop1"),
        ("getProp2", "Prop2"),
        ("getToolLeft", "ToolLeft"),
        ("getToolRight", "ToolRight"),
    ] {
        if let Some(line) = first_with(flag_name) {
            props.push(prop(
                getter,
                lines::input_line(recipe, line, context, false),
            ));
        }
    }
    props
}

/// The dump's `extra` fields (README): skill lists as `<perk id>:<level>` and every line in reading order.
fn extra_fields(recipe: &CraftRecipe) -> Props {
    let skill_ids = |list: &Option<Vec<SkillLevel>>| {
        let texts: Vec<String> = list
            .iter()
            .flatten()
            .map(|s| json::string(&format!("{}:{}", perks()[s.perk].id, s.level)))
            .collect();
        json::array(&texts)
    };
    let io: Vec<String> = recipe.io_lines.iter().map(|l| json::string(l)).collect();
    vec![
        ("xpAward".to_owned(), skill_ids(&recipe.xp_award)),
        (
            "skillRequired".to_owned(),
            skill_ids(&recipe.skill_required),
        ),
        ("autoLearnAny".to_owned(), skill_ids(&recipe.auto_learn_any)),
        ("autoLearnAll".to_owned(), skill_ids(&recipe.auto_learn_all)),
        ("ioLines".to_owned(), json::array(&io)),
    ]
}
