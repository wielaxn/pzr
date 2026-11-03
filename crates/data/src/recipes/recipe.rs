//! A craft recipe and how one block applies onto it (spec craft-recipes.md P1 to P4, P8, P9, M2, N1).

use crate::items::{read_boolean, read_integer};
use crate::script::{Block, DefinitionOrigin, Identity, Part, split_at_first_equals, trim_script};

use super::lines::{InputLine, LineResult, OutputLine, read_input_line, read_output_line};
use super::names::{perk_index, recipe_group};

/// P2 defaults.
const DEFAULT_TIME: i32 = 50;
/// The prefix an icon name gets unless it has it (P2).
const ICON_PREFIX: &str = "Item_";
/// The tag added to an entity's recipe (N1).
pub const ENTITY_RECIPE_TAG: &str = "EntityRecipe";
/// A skill level that does not read as an integer counts as this (P3).
const UNREADABLE_SKILL_LEVEL: i32 = 1;

/// One `<perk>:<level>` element of a skill list (P3); the perk is a position in the perk list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SkillLevel {
    pub perk: usize,
    pub level: i32,
}

/// An `itemMapper` block (P9).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ItemMapper {
    pub name: String,
    pub default: Option<String>,
    /// Result full type and its input patterns, in order.
    pub entries: Vec<(String, Vec<String>)>,
}

/// A craft recipe merged from its definitions (M2).
#[derive(Debug, Clone, PartialEq)]
pub struct CraftRecipe {
    pub identity: Identity,
    pub from_entity: bool,
    pub time: i32,
    pub category: Option<String>,
    pub tags: Vec<String>,
    pub timed_action: Option<String>,
    pub tooltip: Option<String>,
    pub icon: Option<String>,
    pub need_to_be_learn: bool,
    pub skill_required: Option<Vec<SkillLevel>>,
    pub auto_learn_any: Option<Vec<SkillLevel>>,
    pub auto_learn_all: Option<Vec<SkillLevel>>,
    pub xp_award: Option<Vec<SkillLevel>>,
    pub research_all: Vec<usize>,
    pub research_skill_level: Option<i32>,
    pub meta_recipe: Option<String>,
    pub allow_batch_craft: bool,
    pub can_walk: bool,
    pub recipe_group: Option<&'static str>,
    pub on_add_to_menu: Option<String>,
    pub animation: Option<String>,
    pub enabled: bool,
    pub debug_only: bool,
    pub inputs: Vec<InputLine>,
    pub outputs: Vec<OutputLine>,
    /// Every line in reading order, `input:<text>` or `output:<text>` (R8).
    pub io_lines: Vec<String>,
    pub mappers: Vec<ItemMapper>,
}

impl CraftRecipe {
    /// A recipe with no definition applied yet.
    pub fn new(module: &str, name: &str, from_entity: bool) -> CraftRecipe {
        CraftRecipe {
            identity: Identity::new(module, name),
            from_entity,
            time: DEFAULT_TIME,
            category: None,
            tags: Vec::new(),
            timed_action: None,
            tooltip: None,
            icon: None,
            need_to_be_learn: false,
            skill_required: None,
            auto_learn_any: None,
            auto_learn_all: None,
            xp_award: None,
            research_all: Vec::new(),
            research_skill_level: None,
            meta_recipe: None,
            allow_batch_craft: true,
            can_walk: false,
            recipe_group: None,
            on_add_to_menu: None,
            animation: None,
            enabled: true,
            debug_only: false,
            inputs: Vec::new(),
            outputs: Vec::new(),
            io_lines: Vec::new(),
            mappers: Vec::new(),
        }
    }

    /// Whether the recipe has a tag (compared exactly, R3).
    pub fn has_tag(&self, tag: &str) -> bool {
        self.tags.iter().any(|t| t == tag)
    }

    /// Applies one block (a craftRecipe block or an entity's CraftRecipe component) onto the recipe.
    pub fn apply_block(
        &mut self,
        block: &Block<'_>,
        origin: Option<DefinitionOrigin<'_>>,
    ) -> LineResult<()> {
        if let Some(origin) = origin {
            self.identity.add_definition(origin, block.text);
        }
        for part in &block.parts {
            match part {
                Part::Entry(piece) => self.apply_key(piece)?,
                Part::Block(child) => self.apply_child(child)?,
            }
        }
        if self.from_entity {
            self.tags.push(ENTITY_RECIPE_TAG.to_owned());
        }
        Ok(())
    }

    /// P1, P2.
    fn apply_key(&mut self, piece: &str) -> LineResult<()> {
        let Some((key, value)) = split_at_first_equals(piece) else {
            return Ok(());
        };
        let text = || Some(value.to_owned());
        match key.to_ascii_lowercase().as_str() {
            "time" => self.time = read_integer(value).ok_or(format!("time {value}"))?,
            "category" => self.category = text(),
            "tags" => self.tags.extend(
                value
                    .split(';')
                    .map(trim_script)
                    .filter(|t| !t.is_empty())
                    .map(str::to_owned),
            ),
            "timedaction" => self.timed_action = text(),
            "tooltip" => self.tooltip = text(),
            "icon" => self.icon = Some(icon_name(value)),
            "needtobelearn" => self.need_to_be_learn = read_boolean(value),
            "skillrequired" => self.skill_required = Some(skill_list(value, true)?),
            "autolearnany" => self.auto_learn_any = Some(skill_list(value, false)?),
            "autolearnall" => self.auto_learn_all = Some(skill_list(value, false)?),
            "xpaward" => self.xp_award = Some(skill_list(value, false)?),
            "researchall" => {
                self.research_all = value
                    .split(';')
                    .filter_map(|p| perk_index(p.trim()))
                    .collect()
            }
            "researchskilllevel" => {
                self.research_skill_level =
                    Some(read_integer(value).ok_or(format!("research level {value}"))?);
            }
            "metarecipe" => self.meta_recipe = text(),
            "allowbatchcraft" => self.allow_batch_craft = read_boolean(value),
            "canwalk" => self.can_walk = read_boolean(value),
            "recipegroup" => self.recipe_group = recipe_group(value),
            "onaddtomenu" => self.on_add_to_menu = text(),
            "animation" => self.animation = text(),
            "enabled" => self.enabled = read_boolean(value),
            "debugonly" => self.debug_only = read_boolean(value),
            _ => {}
        }
        Ok(())
    }

    /// P4.
    fn apply_child(&mut self, child: &Block<'_>) -> LineResult<()> {
        match child.kind().to_ascii_lowercase().as_str() {
            "inputs" => self.read_inputs(child),
            "outputs" => self.read_outputs(child),
            "itemmapper" => self.read_item_mapper(child),
            "fluidmapper" | "energymapper" => {
                Err(format!("{} blocks are not allowed", child.kind()))
            }
            _ => Ok(()),
        }
    }

    fn line_text(piece: &str) -> &str {
        trim_script(piece)
    }

    /// P6, P8: input lines, `-` and `+` lines attached to the line before them.
    fn read_inputs(&mut self, block: &Block<'_>) -> LineResult<()> {
        for piece in block.entries() {
            let text = Self::line_text(piece);
            if text.starts_with("replace") {
                continue;
            }
            if let Some(rest) = text.strip_prefix('-') {
                let line = read_input_line(trim_script(rest), self.io_lines.len(), true)?;
                let parent = self
                    .inputs
                    .last_mut()
                    .ok_or("an attached line needs an input before it")?;
                if parent.consume_from.is_some() {
                    return Err("a second '-' line for one input".to_owned());
                }
                self.io_lines.push(format!("input:{}", line.text));
                parent.consume_from = Some(Box::new(line));
            } else if let Some(rest) = text.strip_prefix('+') {
                let line = read_output_line(trim_script(rest), self.io_lines.len(), |_| true)?;
                let parent = self
                    .inputs
                    .last_mut()
                    .ok_or("an attached line needs an input before it")?;
                if parent.create_to.is_some() {
                    return Err("a second '+' line for one input".to_owned());
                }
                self.io_lines.push(format!("output:{}", line.text));
                parent.create_to = Some(Box::new(line));
            } else {
                let line = read_input_line(text, self.io_lines.len(), false)?;
                self.register_input_mappers(&line);
                self.io_lines.push(format!("input:{}", line.text));
                self.inputs.push(line);
            }
        }
        Ok(())
    }

    /// P6 `mappers[...]`: the named output mappers exist from now on.
    fn register_input_mappers(&mut self, line: &InputLine) {
        for name in &line.mappers {
            self.mapper_named(name);
        }
    }

    fn mapper_named(&mut self, name: &str) -> &mut ItemMapper {
        let index = match self.mappers.iter().position(|m| m.name == name) {
            Some(index) => index,
            None => {
                self.mappers.push(ItemMapper {
                    name: name.to_owned(),
                    ..ItemMapper::default()
                });
                self.mappers.len() - 1
            }
        };
        &mut self.mappers[index]
    }

    /// P7, P8.
    fn read_outputs(&mut self, block: &Block<'_>) -> LineResult<()> {
        for piece in block.entries() {
            let text = Self::line_text(piece);
            if text.starts_with('-') {
                return Err("a '-' line in outputs".to_owned());
            }
            let known: Vec<String> = self.mappers.iter().map(|m| m.name.clone()).collect();
            let exists = |name: &str| known.iter().any(|k| k == name);
            if let Some(rest) = text.strip_prefix('+') {
                let line = read_output_line(trim_script(rest), self.io_lines.len(), exists)?;
                let parent = self
                    .outputs
                    .last_mut()
                    .ok_or("an attached line needs an output before it")?;
                self.io_lines.push(format!("output:{}", line.text));
                parent.create_to = Some(Box::new(line));
            } else {
                let line = read_output_line(text, self.io_lines.len(), exists)?;
                self.io_lines.push(format!("output:{}", line.text));
                self.outputs.push(line);
            }
        }
        Ok(())
    }

    /// P9.
    fn read_item_mapper(&mut self, block: &Block<'_>) -> LineResult<()> {
        let mapper = self.mapper_named(block.name());
        for (key, value) in block.entries().filter_map(split_at_first_equals) {
            if key == "default" {
                mapper.default = Some(value.to_owned());
                continue;
            }
            let mut patterns = Vec::new();
            for element in value.split(';').map(trim_script).filter(|e| !e.is_empty()) {
                if element.starts_with("fluid$") || element.starts_with("energy$") {
                    return Err(format!("mapper pattern {element}"));
                }
                let pattern = element.rsplit_once('$').map_or(element, |(_, after)| after);
                patterns.push(pattern.to_owned());
            }
            mapper.entries.push((key.to_owned(), patterns));
        }
        Ok(())
    }
}

/// P2: `Item_` is put in front unless the text starts with it.
fn icon_name(value: &str) -> String {
    if value.starts_with(ICON_PREFIX) {
        value.to_owned()
    } else {
        format!("{ICON_PREFIX}{value}")
    }
}

/// P3: `<perk>:<level>` elements; unknown perks skipped, unreadable levels 1, in `SkillRequired` levels of 0 or
/// less left out; an element without `:` removes the recipe.
fn skill_list(value: &str, required: bool) -> LineResult<Vec<SkillLevel>> {
    let mut list = Vec::new();
    for element in value.split(';').map(trim_script).filter(|e| !e.is_empty()) {
        let (perk, level) = element
            .split_once(':')
            .ok_or(format!("skill element {element} has no ':'"))?;
        let Some(perk) = perk_index(perk.trim()) else {
            continue;
        };
        let level = read_integer(level.trim()).unwrap_or(UNREADABLE_SKILL_LEVEL);
        if required && level <= 0 {
            continue;
        }
        list.push(SkillLevel { perk, level });
    }
    Ok(list)
}
