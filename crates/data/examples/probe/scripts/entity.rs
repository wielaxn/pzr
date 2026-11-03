//! Entity lines (spec entity-components.md N7, C1 to C11; README `entity`): every component with the getters Lua
//! has for it, and the extras for sprite faces, menu entries and the recipe component.

use pz_data::LoadedScripts;
use pz_data::entities::{
    ContextEntry, CraftBench, EntityComponent, EntityScript, Face, LogicComponent, SpriteConfig,
    Tile, UiConfig, WallCoveringConfig, display_name_debug, entity_recipe_name,
};
use pz_data::xui_skins::SkinTexts;

use crate::dump::{flag, nested, number, object_text, text};
use crate::json;

use super::{Props, identity_props, line, optional_text, prop};

const COMPONENT_CLASS_VALUES: [(&str, &str); 3] = [
    ("getLoadedScriptBodyCount", "n:0"),
    ("getScriptObjectType", "o:EntityComponent"),
    ("getScriptVersion", "n:-1"),
];
const ENTRY_CLASS: &str =
    "zombie.scripting.entity.components.contextmenuconfig.ContextMenuConfigScript$EntryScript";
const FLUID_SCRIPT_CLASS: &str =
    "zombie.scripting.entity.components.fluids.FluidContainerScript$FluidScript";
const RECIPE_COMPONENT: &str = "CraftRecipeComponent";

pub fn lines(loaded: &LoadedScripts, texts: &SkinTexts<'_>) -> Vec<String> {
    loaded
        .entities
        .entities
        .iter()
        .enumerate()
        .map(|(order, entity)| {
            let mut props = identity_props(&entity.identity, "Entity");
            props.extend(entity_props(entity, loaded, texts));
            let extra = vec![prop("components", components(entity, loaded, texts))];
            line("entity", &entity.identity.name, order, props, extra)
        })
        .collect()
}

fn entity_props(entity: &EntityScript, loaded: &LoadedScripts, texts: &SkinTexts<'_>) -> Props {
    let identity = &entity.identity;
    let debug_name = display_name_debug(&loaded.entities, &loaded.skins, texts, &identity.name);
    vec![
        prop("getDisplayNameDebug", text(&debug_name)),
        prop("getExistsAsVanilla", flag(identity.exists_as_vanilla())),
        prop("getFullName", text(&identity.full_name())),
        prop("getModID", text(identity.source_id())),
        prop("getModuleName", text(&identity.module)),
        prop("getName", text(&identity.name)),
        prop("getRegistry_id", number(f64::from(entity.registry_id))),
        prop(
            "hasComponents",
            flag(!entity.components.components.is_empty()),
        ),
    ]
}

fn components(entity: &EntityScript, loaded: &LoadedScripts, texts: &SkinTexts<'_>) -> String {
    let encoded: Vec<String> = entity
        .components
        .components
        .iter()
        .map(|component| component_json(entity, component, loaded, texts))
        .collect();
    json::array(&encoded)
}

/// The getters every component script has.
fn common_props(entity: &EntityScript, master_only: bool) -> Props {
    let identity = &entity.identity;
    let mut props: Props = COMPONENT_CLASS_VALUES
        .iter()
        .map(|(k, v)| prop(k, json::string(v)))
        .collect();
    props.push(prop("getObsolete", flag(false)));
    props.push(prop("getScriptObjectFullType", text(&identity.full_name())));
    props.push(prop("getScriptObjectName", text(&identity.name)));
    props.push(prop("isDebugOnly", flag(false)));
    props.push(prop("isEnabled", flag(true)));
    props.push(prop("isoMasterOnly", flag(master_only)));
    props
}

fn component_json(
    entity: &EntityScript,
    component: &EntityComponent,
    loaded: &LoadedScripts,
    texts: &SkinTexts<'_>,
) -> String {
    let mut props = common_props(
        entity,
        !matches!(component, EntityComponent::SpriteConfig(_)),
    );
    if !matches!(component, EntityComponent::WallCoveringConfig(_)) {
        props.push(prop("getName", text(&entity.identity.name)));
    }
    let mut extra = Props::new();
    let type_name = match component {
        EntityComponent::UiConfig(ui) => {
            props.extend(ui_props(entity, ui, loaded, texts));
            "UiConfig"
        }
        EntityComponent::SpriteConfig(config) => {
            props.extend(sprite_props(config));
            extra.push(prop("faces", faces_json(config)));
            "SpriteConfig"
        }
        EntityComponent::CraftBench(bench) => {
            props.extend(bench_props(entity, bench, loaded));
            extra.push(prop(
                "fluidChannels",
                json::string(&set_text(&bench.fluid_input_channels)),
            ));
            extra.push(prop(
                "energyChannels",
                json::string(&set_text(&bench.energy_input_channels)),
            ));
            "CraftBench"
        }
        EntityComponent::Logic(logic) => {
            props.extend(logic_props(logic));
            logic_type(logic)
        }
        EntityComponent::ContextMenuConfig(menu) => {
            let objects: Vec<String> = menu
                .entries
                .iter()
                .map(|e| nested(ENTRY_CLASS, entry_props(e)))
                .collect();
            props.push(prop("getEntries", json::array(&objects)));
            let plain: Vec<String> = menu
                .entries
                .iter()
                .map(|e| json::object(&sorted(entry_props(e))))
                .collect();
            extra.push(prop("entries", json::array(&plain)));
            "ContextMenuConfig"
        }
        EntityComponent::WallCoveringConfig(wall) => {
            props.extend(wall_props(wall));
            "WallCoveringConfig"
        }
        EntityComponent::FluidContainer(fluid) => {
            props.extend(fluid_props(fluid));
            "FluidContainer"
        }
        EntityComponent::CraftRecipe => {
            let (recipe_props, translation) = recipe_props(entity, loaded, texts);
            props.extend(recipe_props);
            extra.push(prop("translationName", json::string(&translation)));
            RECIPE_COMPONENT
        }
        other => other.type_name(),
    };
    props.sort();
    let mut fields = vec![
        ("type".to_owned(), json::string(type_name)),
        ("props".to_owned(), json::object(&props)),
    ];
    fields.extend(extra);
    json::object(&fields)
}

fn sorted(mut props: Props) -> Props {
    props.sort();
    props
}

fn logic_type(logic: &LogicComponent) -> &'static str {
    EntityComponent::Logic(logic.clone()).type_name()
}

fn ui_props(
    entity: &EntityScript,
    ui: &UiConfig,
    loaded: &LoadedScripts,
    texts: &SkinTexts<'_>,
) -> Props {
    let name = display_name_debug(
        &loaded.entities,
        &loaded.skins,
        texts,
        &entity.identity.name,
    );
    let mut props = vec![
        prop("getDisplayNameDebug", text(&name)),
        prop("isUiEnabled", flag(ui.ui_enabled)),
    ];
    props.extend(optional_text("getEntityStyle", ui.entity_style.as_deref()));
    props.extend(optional_text("getXuiSkinName", ui.skin_name.as_deref()));
    props
}

fn sprite_props(config: &SpriteConfig) -> Props {
    let mut props = vec![
        prop("getBonusHealth", number(f64::from(config.bonus_health))),
        prop("getBreakSound", text(&config.break_sound)),
        prop("getCanBePadlocked", flag(config.can_be_padlocked)),
        prop("getDontNeedFrame", flag(config.dont_need_frame)),
        prop("getHealth", number(f64::from(config.health))),
        prop("getIsThumpable", flag(config.is_thumpable)),
        prop("getLightRadius", number(f64::from(config.light_radius))),
        prop(
            "getNeedToBeAgainstWall",
            flag(config.need_to_be_against_wall),
        ),
        prop("getNeedWindowFrame", flag(config.need_window_frame)),
        prop(
            "getSkillBaseHealth",
            number(f64::from(config.skill_base_health)),
        ),
        prop("isMultiTile", flag(config.is_multi_tile())),
        prop("isPole", flag(config.is_pole)),
        prop("isProp", flag(config.is_prop)),
        prop("isSingleFace", flag(config.is_single_face())),
        prop("isValid", flag(config.is_valid())),
    ];
    let tiles: Vec<String> = config.tile_names.iter().map(|t| text(t)).collect();
    props.push(prop("getAllTileNames", json::array(&tiles)));
    let stages: Vec<String> = config.previous_stages.iter().map(|t| text(t)).collect();
    props.push(prop("getPreviousStages", json::array(&stages)));
    let optional = [
        ("getCornerSprite", &config.corner_sprite),
        ("getDebugItem", &config.debug_item),
        ("getLightsourceFuel", &config.lightsource_fuel),
        ("getLightsourceItem", &config.lightsource_item),
        ("getOnCreate", &config.on_create),
        ("getOnIsValid", &config.on_is_valid),
        ("getTimedActionOnIsValid", &config.timed_action_on_is_valid),
    ];
    for (getter, value) in optional {
        props.extend(optional_text(getter, value.as_deref()));
    }
    if let Some(tags) = &config.lightsource_tag_item {
        props.push(prop(
            "getLightsourceTagItem",
            json::array(&tags.iter().map(|t| text(t)).collect::<Vec<_>>()),
        ));
    }
    props
}

fn faces_json(config: &SpriteConfig) -> String {
    let faces: Vec<String> = config
        .faces
        .iter()
        .map(|f| f.as_ref().map_or_else(|| "null".to_owned(), face_json))
        .collect();
    json::array(&faces)
}

fn face_json(face: &Face) -> String {
    let layers: Vec<String> = face
        .layers
        .iter()
        .map(|rows| {
            json::array(
                &rows
                    .iter()
                    .map(|r| json::string(&row_text(r)))
                    .collect::<Vec<_>>(),
            )
        })
        .collect();
    let [x, y, z] = face.light_offset;
    json::object(&[
        ("name".to_owned(), json::string(&face.name)),
        ("width".to_owned(), face.width().to_string()),
        ("height".to_owned(), face.height().to_string()),
        ("zLayers".to_owned(), face.layers.len().to_string()),
        ("light".to_owned(), json::string(&format!("{x} {y} {z}"))),
        ("layers".to_owned(), json::array(&layers)),
    ])
}

fn row_text(row: &[Tile]) -> String {
    let words: Vec<&str> = row
        .iter()
        .map(|tile| match tile {
            Tile::Sprite(name) => name.as_str(),
            Tile::EmptySpace { blocks: true } => "-blocks",
            Tile::EmptySpace { blocks: false } => "-free",
        })
        .collect();
    words.join(" ")
}

fn set_text(channels: &[String]) -> String {
    format!("[{}]", channels.join(", "))
}

fn bench_props(entity: &EntityScript, bench: &CraftBench, loaded: &LoadedScripts) -> Props {
    let recipes: Vec<String> = entity
        .bench_recipes(&loaded.recipes.craft_recipes)
        .iter()
        .map(|r| object_text(&format!("CraftRecipe:{}", r.identity.name)))
        .collect();
    let mut props = vec![
        prop(
            "getEnergyInputChannels",
            object_text(&set_text(&bench.energy_input_channels)),
        ),
        prop(
            "getFluidInputChannels",
            object_text(&set_text(&bench.fluid_input_channels)),
        ),
        prop("getRecipes", json::array(&recipes)),
    ];
    if let Some(query) = &bench.recipes {
        props.push(prop("getRecipeTagQuery", text(&query.formatted())));
    }
    props
}

fn logic_props(logic: &LogicComponent) -> Props {
    let mut props = vec![
        prop("getStartMode", object_text(logic.start_mode.name())),
        prop("getCraftProcessorScripts", json::array(&[])),
    ];
    if let Some(query) = &logic.recipes {
        props.push(prop("getRecipeTagQuery", text(&query.formatted())));
    }
    props.extend(optional_text(
        "getInputsGroupName",
        logic.input_group.as_deref(),
    ));
    props.extend(optional_text(
        "getOutputsGroupName",
        logic.output_group.as_deref(),
    ));
    props.extend(optional_text("getActionAnim", logic.action_anim.as_deref()));
    props
}

fn entry_props(entry: &ContextEntry) -> Props {
    let mut props = vec![
        prop("getAllowDistance", flag(entry.allow_distance)),
        prop("getTime", number(f64::from(entry.time))),
    ];
    let optional = [
        ("getMenu", &entry.menu),
        ("getIcon", &entry.icon),
        ("getTimedAction", &entry.timed_action),
        ("getOpenWindow", &entry.open_window),
        ("getCustomSubmenu", &entry.custom_submenu),
        ("getCustomFunction", &entry.custom_function),
        ("getExtraParam", &entry.extra_param),
    ];
    for (getter, value) in optional {
        props.extend(optional_text(getter, value.as_deref()));
    }
    props
}

fn wall_props(wall: &WallCoveringConfig) -> Props {
    let mut props = Props::new();
    if let Some(kind) = wall.covering_type {
        props.push(prop("getType", object_text(kind)));
        props.push(prop("getTypeString", text(kind)));
    }
    if let Some(sign) = wall.sign {
        props.push(prop("getSignIndex", number(f64::from(sign))));
    }
    props.extend(optional_text(
        "getSignSpriteName",
        wall.sign_sprite_name().as_deref(),
    ));
    props.extend(optional_text("getName", wall.name.as_deref()));
    props
}

fn fluid_props(fluid: &pz_data::entities::FluidContainerComponent) -> Props {
    let Some(component) = &fluid.component else {
        return Props::new();
    };
    let settings = component.fluid_container_settings();
    let number32 = |n: f32| number(f64::from(n));
    let mut props = vec![
        prop("getCapacity", number32(settings.capacity)),
        prop("getContainerName", text(&settings.container_name)),
        prop("getCanEmpty", flag(settings.can_empty)),
        prop("getInputLocked", flag(settings.input_locked)),
        prop("isHiddenAmount", flag(settings.hidden_amount)),
        prop(
            "isFilledWithCleanWater",
            flag(settings.fills_with_clean_water),
        ),
        prop(
            "isInitialFluidsIsRandom",
            flag(settings.initial_fluids_are_random),
        ),
        prop("getRainCatcher", number32(settings.rain_factor)),
        prop("getTransferRate", number32(settings.transfer_rate)),
        prop("getCustomDrinkSound", text(&settings.custom_drink_sound)),
    ];
    if let Some(filter) = &component.whitelist {
        props.push(prop(
            "getWhitelistCopy",
            object_text(&filter.display_text()),
        ));
    }
    if let Some(filter) = &component.blacklist {
        props.push(prop(
            "getBlacklistCopy",
            object_text(&filter.display_text()),
        ));
    }
    if !fluid.initial_fluids.is_empty() {
        let fluids: Vec<String> = fluid
            .initial_fluids
            .iter()
            .map(|(name, fraction)| {
                nested(
                    FLUID_SCRIPT_CLASS,
                    vec![
                        prop("getFluid", object_text(&format!("Fluid:{name}"))),
                        prop("getFluidType", text(name)),
                        prop("getPercentage", number32(*fraction)),
                    ],
                )
            })
            .collect();
        props.push(prop("getInitialFluids", json::array(&fluids)));
    }
    props
}

/// The recipe component: the first tag of the entity's recipe is its build category (N1), the recipe is found by
/// the entity's name, and the translation name comes from the skin (K19).
fn recipe_props(
    entity: &EntityScript,
    loaded: &LoadedScripts,
    texts: &SkinTexts<'_>,
) -> (Props, String) {
    let name = &entity.identity.name;
    let recipe = loaded
        .recipes
        .entity_recipes
        .iter()
        .find(|r| &r.identity.name == name);
    let mut props = vec![prop(
        "getCraftRecipe",
        object_text(&format!("CraftRecipe:{name}")),
    )];
    let category = recipe
        .and_then(|r| r.tags.first())
        .map_or("", String::as_str);
    props.push(prop("getBuildCategory", text(category)));
    let translation = entity_recipe_name(&loaded.entities, &loaded.skins, texts, name);
    (props, translation)
}
