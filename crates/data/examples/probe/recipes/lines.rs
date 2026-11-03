//! Encoding of recipe input and output lines (spec craft-recipes.md L1 to L8, K1 to K3).

use pz_data::recipes::view::{
    LineContext, line_can_be_done_from_floor, records_input, shown_item_mode,
};
use pz_data::recipes::{
    CraftRecipe, FluidMode, InputLine, ItemMode, OutputLine, OutputResult, Resource,
};

use crate::dump::{flag, nested, number, object_text, text};
use crate::json;

/// Text forms Lua shows for these objects; spec craft-recipes.md and the harness README say to take them from the
/// golden.
const INPUT_CLASS: &str = "zombie.scripting.entity.components.crafting.InputScript";
const OUTPUT_CLASS: &str = "zombie.scripting.entity.components.crafting.OutputScript";
const OUTPUT_MAPPER_CLASS: &str = "zombie.entity.components.crafting.recipe.OutputMapper";
const MAPPER_ENTRY_TEXT: &str =
    "zombie.entity.components.crafting.recipe.OutputMapper$OutputEntree@ADDR";
const PARENT_LINE_TEXT: &str = "zombie.scripting.entity.components.crafting.InputScript@ADDR";

/// L6: flag getters that are true when their flag is listed.
const FLAG_GETTERS: [(&str, &str); 19] = [
    ("isProp1", "Prop1"),
    ("isProp2", "Prop2"),
    ("isToolLeft", "ToolLeft"),
    ("isToolRight", "ToolRight"),
    ("isWorn", "IsWorn"),
    ("isNotWorn", "IsNotWorn"),
    ("isFull", "IsFull"),
    ("isEmpty", "IsEmpty"),
    ("isDamaged", "IsDamaged"),
    ("isUndamaged", "IsUndamaged"),
    ("isWholeFoodItem", "IsWholeFoodItem"),
    ("isUncookedFoodItem", "IsUncookedFoodItem"),
    ("isCookedFoodItem", "IsCookedFoodItem"),
    ("isHeadPart", "IsHeadPart"),
    ("isSharpenable", "IsSharpenable"),
    ("isNotDull", "IsNotDull"),
    ("isEmptyContainer", "IsEmptyContainer"),
    ("isExclusive", "IsExclusive"),
    ("isItemCount", "ItemCount"),
];

type Props = Vec<(String, String)>;

fn prop(name: &str, value: String) -> (String, String) {
    (name.to_owned(), value)
}

fn reference_list(kind: &str, names: &[String]) -> String {
    let encoded: Vec<String> = names
        .iter()
        .map(|n| object_text(&format!("{kind}:{n}")))
        .collect();
    json::array(&encoded)
}

fn mode_text(mode: ItemMode) -> &'static str {
    match mode {
        ItemMode::Use => "Normal",
        ItemMode::Keep => "Keep",
        ItemMode::Destroy => "Destroy",
    }
}

/// L1, L2, K1: values every line has.
fn common_props(
    text_value: &str,
    index: usize,
    resource: Resource,
    amount: pz_data::recipes::Amount,
    shaped: i32,
) -> Props {
    vec![
        prop("getOriginalLine", text(text_value)),
        prop("getResourceType", object_text(resource.shown())),
        prop("getRecipeLineIndex", number(index as f64)),
        prop("getShapedIndex", number(f64::from(shaped))),
        prop("getAmount", number(f64::from(amount.amount))),
        prop("getMaxAmount", number(f64::from(amount.max))),
        prop("getIntAmount", number(f64::from(amount.amount.trunc()))),
        prop("getIntMaxAmount", number(f64::from(amount.max.trunc()))),
        prop("isVariableAmount", flag(amount.amount != amount.max)),
        prop("isApplyOnTick", flag(false)),
    ]
}

fn fluid_mode_props(resource: Resource, mode: FluidMode, with_mixture: bool) -> Props {
    let is_fluid = resource == Resource::Fluid;
    let mut props = vec![
        prop("getFluidMatchMode", object_text(mode.shown())),
        prop("isFluidExact", flag(is_fluid && mode == FluidMode::Exact)),
        prop(
            "isFluidPrimary",
            flag(is_fluid && mode == FluidMode::Primary),
        ),
        prop(
            "isFluidAnything",
            flag(is_fluid && mode == FluidMode::Anything),
        ),
    ];
    if with_mixture {
        props.push(prop(
            "isFluidMixture",
            flag(is_fluid && mode == FluidMode::Mixture),
        ));
    }
    props
}

/// One input line as a nested object; `parent` is true for a line attached with `-`.
pub fn input_line(
    recipe: &CraftRecipe,
    line: &InputLine,
    context: &LineContext<'_>,
    parent: bool,
) -> String {
    let mut props = common_props(
        &line.text,
        line.index,
        line.resource,
        line.amount,
        line.shaped_index,
    );
    props.extend(fluid_mode_props(line.resource, line.fluid_mode, true));
    props.extend(item_choice_props(line, context));
    props.extend(flag_props(recipe, line));
    props.extend([
        prop("hasParentScript", flag(parent)),
        prop("hasConsumeFromItem", flag(line.consume_from.is_some())),
        prop("hasCreateToItem", flag(line.create_to.is_some())),
    ]);
    if parent {
        props.push(prop("getParentScript", object_text(PARENT_LINE_TEXT)));
    }
    if let Some(consume) = &line.consume_from {
        props.push(prop(
            "getConsumeFromItemScript",
            input_line(recipe, consume, context, true),
        ));
    }
    if let Some(create) = &line.create_to {
        props.push(prop(
            "getCreateToItemScript",
            output_line(recipe, create, context),
        ));
    }
    nested(INPUT_CLASS, props)
}

/// L3, L4, L6, L7: what the line accepts and can take.
fn item_choice_props(line: &InputLine, context: &LineContext<'_>) -> Props {
    let mode = shown_item_mode(line);
    let possible = context.possible_input_items(line);
    let tags: Vec<String> = line
        .tags
        .iter()
        .map(|t| object_text(&format!("ItemTag:{t}")))
        .collect();
    let names: Vec<String> = match line.resource {
        Resource::Item => line.names.iter().map(|n| text(n)).collect(),
        _ => Vec::new(),
    };
    vec![
        prop("getItemApplyMode", object_text(mode_text(mode))),
        prop("isKeep", flag(mode == ItemMode::Keep)),
        prop("isDestroy", flag(mode == ItemMode::Destroy)),
        prop("getItems", json::array(&names)),
        prop(
            "getItemTags",
            json::object(&[("set".to_owned(), json::array(&tags))]),
        ),
        prop("isAcceptsAnyItem", flag(line.accepts_any_item())),
        prop("isAcceptsAnyFluid", flag(line.accepts_any_fluid())),
        prop("isAcceptsAnyEnergy", flag(line.accepts_any_energy())),
        prop(
            "hasPossibleFrozenFoodInputItems",
            flag(context.has_possible_frozen_food(&possible)),
        ),
        prop("getPossibleInputItems", reference_list("Item", &possible)),
        prop(
            "getPossibleInputFluids",
            reference_list("Fluid", &context.possible_input_fluids(line)),
        ),
        prop(
            "getPossibleInputEnergies",
            reference_list("Energy", &context.possible_input_energies(line)),
        ),
    ]
}

/// L6: the flag getters.
fn flag_props(recipe: &CraftRecipe, line: &InputLine) -> Props {
    let mut props = vec![
        prop(
            "isTool",
            flag(line.has_flag("ToolLeft") || line.has_flag("ToolRight")),
        ),
        prop("isHandcraftOnly", flag(line.has_flag("HandcraftOnly"))),
        prop("isAutomationOnly", flag(line.has_flag("AutomationOnly"))),
        prop(
            "isCanBeDoneFromFloor",
            flag(line_can_be_done_from_floor(recipe, line)),
        ),
        prop("isRecordInput", flag(records_input(recipe, line))),
        prop("isReplace", flag(false)),
    ];
    props.extend(
        FLAG_GETTERS
            .iter()
            .map(|(getter, name)| prop(getter, flag(line.has_flag(name)))),
    );
    props
}

/// One output line as a nested object (K1 to K3).
pub fn output_line(recipe: &CraftRecipe, line: &OutputLine, context: &LineContext<'_>) -> String {
    let mut props = common_props(
        &line.text,
        line.index,
        line.resource,
        line.amount,
        line.shaped_index,
    );
    props.extend(fluid_mode_props(line.resource, line.fluid_mode, false));
    let results = context.possible_result_items(recipe, line);
    let named = |kind: Resource| match (&line.result, line.resource == kind) {
        (OutputResult::Named(name), true) => vec![name.clone()],
        _ => Vec::new(),
    };
    props.extend([
        prop("getChance", number(f64::from(line.chance))),
        prop("getItemApplyMode", object_text("Normal")),
        prop("isCreateUses", flag(line.resource == Resource::Item)),
        prop(
            "isHandcraftOnly",
            flag(line.flags.iter().any(|f| f == "HandcraftOnly")),
        ),
        prop(
            "isAutomationOnly",
            flag(line.flags.iter().any(|f| f == "AutomationOnly")),
        ),
        prop("isReplaceInput", flag(false)),
        prop("getPossibleResultItems", reference_list("Item", &results)),
        prop(
            "getPossibleResultFluids",
            reference_list("Fluid", &named(Resource::Fluid)),
        ),
        prop(
            "getPossibleResultEnergies",
            reference_list("Energy", &named(Resource::Energy)),
        ),
        prop("hasCreateToItem", flag(line.create_to.is_some())),
    ]);
    if let Some(fluid) = named(Resource::Fluid).first() {
        props.push(prop("getFluid", object_text(&format!("Fluid:{fluid}"))));
    }
    if let Some(energy) = named(Resource::Energy).first() {
        props.push(prop("getEnergy", object_text(&format!("Energy:{energy}"))));
    }
    if line.resource == Resource::Item {
        props.push(prop(
            "getOutputMapper",
            output_mapper(recipe, line, &results),
        ));
    }
    if let Some(create) = &line.create_to {
        props.push(prop(
            "getCreateToItemScript",
            output_line(recipe, create, context),
        ));
    }
    nested(OUTPUT_CLASS, props)
}

/// K2: the mapper object of an item output line.
fn output_mapper(recipe: &CraftRecipe, line: &OutputLine, results: &[String]) -> String {
    let entries = match &line.result {
        OutputResult::Mapper(name) => recipe
            .mappers
            .iter()
            .find(|m| &m.name == name)
            .map_or(0, |m| m.entries.len()),
        OutputResult::Named(_) => 0,
    };
    let entry_texts: Vec<String> = (0..entries)
        .map(|_| object_text(MAPPER_ENTRY_TEXT))
        .collect();
    let props = vec![
        prop("getResultItems", reference_list("Item", results)),
        prop("getEntrees", json::array(&entry_texts)),
        prop("isEmpty", flag(false)),
    ];
    nested(OUTPUT_MAPPER_CLASS, props)
}
