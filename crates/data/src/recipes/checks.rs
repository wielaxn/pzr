//! The checks made when the world starts, after every script is read: an error here refuses the world (spec
//! craft-recipes.md V2, V4, V6, V7; fluids.md F9; item-derived-properties.md C5a).

use std::collections::HashSet;
use std::fmt;

use crate::fluids::{BlendFilter, FluidCatalog, category_index};
use crate::items::{ComponentKind, ItemCatalog, is_registered_tag};

use super::RecipeCatalog;
use super::lines::{InputLine, OutputLine, OutputResult, Resource};
use super::link::find_item;
use super::recipe::CraftRecipe;

/// V4: flags at most one input of a recipe may carry.
const SINGLE_USE_FLAGS: [&str; 4] = ["Prop1", "Prop2", "ToolLeft", "ToolRight"];
/// The name meaning "anything" in a fluid or energy list.
const ANY_NAME: &str = "*";
/// V2: the amount a line with an attached line must have.
const ATTACHED_PARENT_AMOUNT: f32 = 1.0;

/// One reason the world cannot start, naming what is wrong.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorldStartError {
    /// The recipe, fluid or item (full name) the error is about.
    pub subject: String,
    pub reason: String,
}

impl fmt::Display for WorldStartError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.subject, self.reason)
    }
}

/// What the world-start checks look things up in.
pub struct CheckContext<'a> {
    pub items: &'a ItemCatalog,
    pub fluids: &'a FluidCatalog,
    pub recipes: &'a RecipeCatalog,
    /// Every tag some item carries.
    pub carried_tags: HashSet<&'a str>,
}

/// V7: every world-start error, all recipes first (entity recipes, then craft recipes), then fluid and item
/// filters.
pub fn world_start_errors(context: &CheckContext<'_>) -> Vec<WorldStartError> {
    let mut errors = Vec::new();
    let recipes = context
        .recipes
        .entity_recipes
        .iter()
        .chain(&context.recipes.craft_recipes);
    for recipe in recipes {
        let mut report = |reason: String| {
            errors.push(WorldStartError {
                subject: recipe.identity.full_name(),
                reason,
            })
        };
        check_recipe(context, recipe, &mut report);
    }
    errors.extend(filter_errors(context));
    errors
}

fn check_recipe(context: &CheckContext<'_>, recipe: &CraftRecipe, report: &mut impl FnMut(String)) {
    for line in &recipe.inputs {
        check_input(context, line, report);
        if let Some(attached) = &line.consume_from {
            check_input(context, attached, report);
        }
        if let Some(attached) = &line.create_to {
            check_output(context, recipe, attached, report);
        }
        check_attachments(line, report);
    }
    for line in &recipe.outputs {
        check_output(context, recipe, line, report);
        if line.create_to.is_some() && !is_single_item_line(line.resource, line.amount.amount) {
            report(format!(
                "output '{}' has an attached line but is not an item line of amount 1",
                line.text
            ));
        }
    }
    for flag in SINGLE_USE_FLAGS {
        if recipe
            .inputs
            .iter()
            .filter(|line| line.has_flag(flag))
            .count()
            > 1
        {
            report(format!("more than one input has flag {flag}"));
        }
    }
    check_timed_action(context, recipe, report);
}

fn is_single_item_line(resource: Resource, amount: f32) -> bool {
    resource == Resource::Item && amount == ATTACHED_PARENT_AMOUNT
}

/// V2: attached lines need an item parent of amount 1, and not a `-` and a `+` line of the same kind.
fn check_attachments(line: &InputLine, report: &mut impl FnMut(String)) {
    let has_attached = line.consume_from.is_some() || line.create_to.is_some();
    if has_attached && !is_single_item_line(line.resource, line.amount.amount) {
        report(format!(
            "input '{}' has an attached line but is not an item line of amount 1",
            line.text
        ));
    }
    if let (Some(consume), Some(create)) = (&line.consume_from, &line.create_to)
        && consume.resource == create.resource
    {
        report(format!(
            "input '{}' has a '-' and a '+' line of the same kind",
            line.text
        ));
    }
}

/// V2: the tags, fluids, fluid categories and energies an input names must exist.
fn check_input(context: &CheckContext<'_>, line: &InputLine, report: &mut impl FnMut(String)) {
    for tag in &line.tags {
        if !is_registered_tag(tag) {
            report(format!("input tag {tag} is not a registered tag"));
        } else if !context.carried_tags.contains(tag.as_str()) {
            report(format!("input tag {tag} is carried by no item"));
        }
    }
    let named = line.names.iter().filter(|n| n.as_str() != ANY_NAME);
    match line.resource {
        Resource::Fluid => {
            named
                .filter(|n| context.fluids.fluid(n).is_none())
                .for_each(|n| report(format!("no fluid {n}")));
            for category in line
                .fluid_categories
                .iter()
                .filter(|c| category_index(c).is_none())
            {
                report(format!("no fluid category {category}"));
            }
        }
        Resource::Energy => {
            named
                .filter(|n| context.fluids.energy(n).is_none())
                .for_each(|n| report(format!("no energy {n}")));
        }
        Resource::Item => {}
    }
}

/// V2: an output's item, mapper results and patterns, fluid or energy must exist.
fn check_output(
    context: &CheckContext<'_>,
    recipe: &CraftRecipe,
    line: &OutputLine,
    report: &mut impl FnMut(String),
) {
    let modules = &context.recipes.modules;
    let item_missing = |name: &str| find_item(context.items, modules, name).is_none();
    match (&line.result, line.resource) {
        (OutputResult::Named(name), Resource::Item) if item_missing(name) => {
            report(format!("no output item {name}"))
        }
        (OutputResult::Named(name), Resource::Fluid) if context.fluids.fluid(name).is_none() => {
            report(format!("no output fluid {name}"));
        }
        (OutputResult::Named(name), Resource::Energy) if context.fluids.energy(name).is_none() => {
            report(format!("no output energy {name}"));
        }
        (OutputResult::Mapper(mapper), _) => {
            let Some(mapper) = recipe.mappers.iter().find(|m| &m.name == mapper) else {
                return;
            };
            let names = mapper.default.iter().chain(
                mapper
                    .entries
                    .iter()
                    .flat_map(|(r, p)| std::iter::once(r).chain(p)),
            );
            for name in names.filter(|n| item_missing(n)) {
                report(format!(
                    "output mapper {} names no item {name}",
                    mapper.name
                ));
            }
        }
        _ => {}
    }
}

/// V6: a `timedAction` must name a timed action block (looked up like an item name).
fn check_timed_action(
    context: &CheckContext<'_>,
    recipe: &CraftRecipe,
    report: &mut impl FnMut(String),
) {
    let Some(name) = &recipe.timed_action else {
        return;
    };
    let actions = &context.recipes.timed_actions;
    if !actions.contains(name) && !actions.contains(&format!("Base.{name}")) {
        report(format!("no timed action {name}"));
    }
}

/// F9 and C5a: the fluids and categories of every blend list and container filter must exist.
fn filter_errors(context: &CheckContext<'_>) -> Vec<WorldStartError> {
    let mut errors = Vec::new();
    let mut check = |subject: String, filter: &BlendFilter| {
        for name in filter
            .fluids
            .iter()
            .filter(|n| context.fluids.fluid(n).is_none())
        {
            errors.push(WorldStartError {
                subject: subject.clone(),
                reason: format!("filter names no fluid {name}"),
            });
        }
        for name in &filter.unknown_categories {
            errors.push(WorldStartError {
                subject: subject.clone(),
                reason: format!("filter names no category {name}"),
            });
        }
    };
    for fluid in &context.fluids.fluids {
        let lists = [&fluid.blend_whitelist, &fluid.blend_blacklist];
        lists
            .into_iter()
            .flatten()
            .for_each(|f| check(fluid.identity.full_name(), f));
    }
    for item in context.items.all() {
        let containers = item
            .components()
            .iter()
            .filter(|c| c.kind == ComponentKind::FluidContainer);
        for component in containers {
            let lists = [&component.whitelist, &component.blacklist];
            lists
                .into_iter()
                .flatten()
                .for_each(|f| check(item.full_type(), f));
        }
    }
    errors
}
