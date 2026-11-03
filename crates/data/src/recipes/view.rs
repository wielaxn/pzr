//! Recipe and line values that follow from several settings, or from the items and fluids (spec craft-recipes.md
//! R3, R4, R6, L4, L6, L7, K2, O4).

use std::collections::HashMap;

use crate::fluids::{FLUID_CATEGORIES, FluidCatalog};
use crate::hashing::{hash_table_order_of_hashes, in_hash_order};
use crate::items::{ComponentKind, ItemCatalog, KeyValue, find_item_key};

use super::find_item;
use super::lines::{InputLine, ItemMode, OutputLine, OutputResult, Resource};
use super::link::items_by_tag;
use super::names::tag_hash;
use super::recipe::{CraftRecipe, ENTITY_RECIPE_TAG, SkillLevel};

const CANNOT_BE_RESEARCHED_TAG: &str = "CannotBeResearched";
const CAN_ALWAYS_BE_RESEARCHED_TAG: &str = "CanAlwaysBeResearched";
const FLOOR_TAG_AND_FLAG: &str = "CanBeDoneFromFloor";
/// R4: research level bounds and the share of the skill level it takes.
const MAX_RESEARCH_LEVEL: i32 = 10;
const RESEARCH_SHARE_NUMERATOR: i32 = 2;
const RESEARCH_SHARE_DENOMINATOR: i32 = 3;
const FOOD_TYPE: &str = "base:food";
const DRAINABLE_TYPE: &str = "base:drainable";

/// R3.
pub fn can_be_researched(recipe: &CraftRecipe) -> bool {
    recipe.need_to_be_learn && !recipe.has_tag(CANNOT_BE_RESEARCHED_TAG)
}

/// R3.
pub fn can_always_be_researched(recipe: &CraftRecipe) -> bool {
    can_be_researched(recipe)
        && (recipe.has_tag(CAN_ALWAYS_BE_RESEARCHED_TAG) || research_skill_level(recipe) == 0)
}

fn highest_level(list: Option<&Vec<SkillLevel>>) -> i32 {
    list.into_iter()
        .flatten()
        .map(|s| s.level)
        .max()
        .unwrap_or(0)
}

/// R6: the first required skill with the highest level.
pub fn highest_required_skill(recipe: &CraftRecipe) -> Option<SkillLevel> {
    let highest = highest_level(recipe.skill_required.as_ref());
    recipe
        .skill_required
        .iter()
        .flatten()
        .find(|s| s.level == highest && highest > 0)
        .copied()
}

/// R6: `getHighestSkillRequirement`.
pub fn highest_skill_requirement(recipe: &CraftRecipe) -> i32 {
    highest_level(recipe.skill_required.as_ref())
}

/// R4: two thirds of a level, rounded half up, at least 1.
fn research_share(level: i32) -> i32 {
    let rounded = (level * RESEARCH_SHARE_NUMERATOR * 2 + RESEARCH_SHARE_DENOMINATOR)
        / (RESEARCH_SHARE_DENOMINATOR * 2);
    rounded.max(1)
}

/// R4: `getResearchSkillLevel`.
pub fn research_skill_level(recipe: &CraftRecipe) -> i32 {
    if let Some(level) = recipe.research_skill_level {
        return level.clamp(0, MAX_RESEARCH_LEVEL);
    }
    let required = highest_level(recipe.skill_required.as_ref());
    if required > 0 {
        return research_share(required);
    }
    let any = highest_level(recipe.auto_learn_any.as_ref());
    let all = if recipe.auto_learn_any.is_some() {
        highest_level(recipe.auto_learn_all.as_ref())
    } else {
        0
    };
    let level = required.max(any).max(all);
    if level > 0 { research_share(level) } else { 0 }
}

/// L6: the apply mode Lua shows: an input with an attached `+` line is Keep, one with a `-` line is Keep unless
/// Destroy.
pub fn shown_item_mode(line: &InputLine) -> ItemMode {
    if line.create_to.is_some()
        || (line.consume_from.is_some() && line.item_mode != ItemMode::Destroy)
    {
        ItemMode::Keep
    } else {
        line.item_mode
    }
}

/// L6: `isRecordInput`.
pub fn records_input(recipe: &CraftRecipe, line: &InputLine) -> bool {
    if line.has_flag("RecordInput") {
        return true;
    }
    if shown_item_mode(line) == ItemMode::Keep || line.has_flag("DontRecordInput") {
        return false;
    }
    recipe.has_tag(ENTITY_RECIPE_TAG)
}

/// L6: `isCanBeDoneFromFloor` of a line.
pub fn line_can_be_done_from_floor(recipe: &CraftRecipe, line: &InputLine) -> bool {
    line.has_flag(FLOOR_TAG_AND_FLAG) || recipe.has_tag(FLOOR_TAG_AND_FLAG)
}

/// K2: the names an item output line can make: its item, or a mapper's default then each entry's result.
pub fn output_result_names(recipe: &CraftRecipe, output: &OutputLine) -> Vec<String> {
    if output.resource != Resource::Item {
        return Vec::new();
    }
    match &output.result {
        OutputResult::Named(name) => vec![name.clone()],
        OutputResult::Mapper(name) => match recipe.mappers.iter().find(|m| &m.name == name) {
            Some(mapper) => mapper
                .default
                .iter()
                .cloned()
                .chain(mapper.entries.iter().map(|(r, _)| r.clone()))
                .collect(),
            None => Vec::new(),
        },
    }
}

/// What line values are computed against: the items, fluids and their list orders.
pub struct LineContext<'a> {
    pub items: &'a ItemCatalog,
    pub fluids: &'a FluidCatalog,
    pub modules: &'a [String],
    /// O4: every item in all-items order.
    pub all_items: Vec<String>,
    pub by_tag: HashMap<String, Vec<String>>,
}

impl<'a> LineContext<'a> {
    pub fn new(
        items: &'a ItemCatalog,
        fluids: &'a FluidCatalog,
        modules: &'a [String],
    ) -> LineContext<'a> {
        let all_items = all_items_order(items, modules);
        let by_tag = items_by_tag(items, &all_items);
        LineContext {
            items,
            fluids,
            modules,
            all_items,
            by_tag,
        }
    }

    /// L4: the items an input line can take, as full types in order.
    pub fn possible_input_items(&self, line: &InputLine) -> Vec<String> {
        if line.accepts_any_item() {
            return self.any_item_choices(line);
        }
        let mut written: Vec<&str> = Vec::new();
        let mut items = Vec::new();
        for name in &line.names {
            let new_text = !written.contains(&name.as_str());
            written.push(name);
            if let (true, Some(item)) = (new_text, find_item(self.items, self.modules, name)) {
                items.push(item.full_type());
            }
        }
        let mut from_tags: Vec<String> = Vec::new();
        for tag in ordered_tags(&line.tags) {
            for full_type in self.by_tag.get(tag).into_iter().flatten() {
                if !written.contains(&full_type.as_str()) && !from_tags.contains(full_type) {
                    from_tags.push(full_type.clone());
                }
            }
        }
        items.extend(from_tags);
        items
    }

    fn any_item_choices(&self, line: &InputLine) -> Vec<String> {
        let attached_kind = |kind: Resource| {
            line.consume_from
                .as_ref()
                .is_some_and(|l| l.resource == kind)
                || line.create_to.as_ref().is_some_and(|l| l.resource == kind)
        };
        let keep: Box<dyn Fn(&str) -> bool> =
            if line.has_flag("ItemIsFluid") || attached_kind(Resource::Fluid) {
                Box::new(|full| self.has_fluid_container(full))
            } else if line.has_flag("ItemIsEnergy") || attached_kind(Resource::Energy) {
                Box::new(|full| {
                    self.items.get(full).and_then(|i| i.item_type()) == Some(DRAINABLE_TYPE)
                })
            } else {
                Box::new(|_| true)
            };
        self.all_items
            .iter()
            .filter(|full| keep(full))
            .cloned()
            .collect()
    }

    fn has_fluid_container(&self, full_type: &str) -> bool {
        self.items.get(full_type).is_some_and(|i| {
            i.components()
                .iter()
                .any(|c| c.kind == ComponentKind::FluidContainer)
        })
    }

    /// L7: some possible item is food that can freeze.
    pub fn has_possible_frozen_food(&self, possible: &[String]) -> bool {
        let cant_freeze = find_item_key("cantbefrozen");
        possible
            .iter()
            .filter_map(|full| self.items.get(full))
            .any(|item| {
                let frozen_blocked = cant_freeze
                    .and_then(|id| item.script_value(id))
                    .is_some_and(|v| *v == KeyValue::Boolean(true));
                item.item_type() == Some(FOOD_TYPE) && !frozen_blocked
            })
    }

    /// L7: the fluids an input line allows, in fluid order.
    pub fn possible_input_fluids(&self, line: &InputLine) -> Vec<String> {
        let names: &[String] = if line.resource == Resource::Fluid {
            &line.names
        } else {
            &[]
        };
        self.fluids
            .fluids
            .iter()
            .filter(|fluid| {
                if line.accepts_any_fluid() {
                    return true;
                }
                let named = names.is_empty() || names.contains(&fluid.identity.name);
                let in_category = line.fluid_categories.is_empty()
                    || line.fluid_categories.iter().any(|c| {
                        FLUID_CATEGORIES
                            .iter()
                            .position(|k| k == c)
                            .is_some_and(|i| fluid.categories.contains(&i))
                    });
                named && in_category
            })
            .map(|fluid| fluid.identity.name.clone())
            .collect()
    }

    /// L7: all energies for `*`, else the listed energies without repeats.
    pub fn possible_input_energies(&self, line: &InputLine) -> Vec<String> {
        if line.accepts_any_energy() {
            return self
                .fluids
                .energies
                .iter()
                .map(|e| e.identity.name.clone())
                .collect();
        }
        let mut listed = Vec::new();
        if line.resource == Resource::Energy {
            for name in &line.names {
                if !listed.contains(name) {
                    listed.push(name.clone());
                }
            }
        }
        listed
    }

    /// K2: the full types an output line can make, repeats kept.
    pub fn possible_result_items(&self, recipe: &CraftRecipe, output: &OutputLine) -> Vec<String> {
        output_result_names(recipe, output)
            .iter()
            .filter_map(|name| find_item(self.items, self.modules, name).map(|i| i.full_type()))
            .collect()
    }
}

/// O4: modules in first-met order, within a module the item names in hash order.
pub(crate) fn all_items_order(items: &ItemCatalog, modules: &[String]) -> Vec<String> {
    let mut order = Vec::with_capacity(items.len());
    for module in modules {
        let names: Vec<&str> = items
            .all()
            .iter()
            .filter(|i| i.module() == module)
            .map(|i| i.name())
            .collect();
        order.extend(
            in_hash_order(&names)
                .into_iter()
                .map(|i| format!("{module}.{}", names[i])),
        );
    }
    order
}

/// T2: a line's registered tags ordered by their hash values; a name that is not a registered tag is no tag (T3).
fn ordered_tags(tags: &[String]) -> Vec<&String> {
    let registered: Vec<(&String, u32)> = tags
        .iter()
        .filter_map(|t| tag_hash(t).map(|h| (t, h)))
        .collect();
    let hashes: Vec<u32> = registered.iter().map(|(_, h)| *h).collect();
    hash_table_order_of_hashes(&hashes)
        .into_iter()
        .map(|i| registered[i].0)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn research_share_is_two_thirds_rounded_half_up_and_at_least_one() {
        assert_eq!(research_share(1), 1);
        assert_eq!(research_share(2), 1);
        assert_eq!(research_share(3), 2);
        assert_eq!(research_share(4), 3);
        assert_eq!(research_share(6), 4);
        assert_eq!(research_share(10), 7);
    }
}
