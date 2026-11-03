//! Input and output lines of a craft recipe (spec craft-recipes.md P5 to P8, P10).

use crate::items::{normalise_identifier, read_integer, read_number};

use super::names::{is_input_flag, is_output_flag};

/// What a line takes or makes (P5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Resource {
    Item,
    Fluid,
    Energy,
}

impl Resource {
    fn of_word(word: &str) -> Option<Resource> {
        match word.to_ascii_lowercase().as_str() {
            "item" => Some(Resource::Item),
            "fluid" => Some(Resource::Fluid),
            "energy" => Some(Resource::Energy),
            _ => None,
        }
    }

    /// The name Lua shows (`getResourceType`).
    pub fn shown(self) -> &'static str {
        match self {
            Resource::Item => "Item",
            Resource::Fluid => "Fluid",
            Resource::Energy => "Energy",
        }
    }
}

/// How an input item is used (P6 `mode:`; L6).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ItemMode {
    Use,
    Keep,
    Destroy,
}

/// How a fluid line matches (P6, P7 `mode:`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FluidMode {
    Exact,
    Primary,
    Mixture,
    Anything,
}

impl FluidMode {
    /// The name Lua shows (`getFluidMatchMode`).
    pub fn shown(self) -> &'static str {
        match self {
            FluidMode::Exact => "Exact",
            FluidMode::Primary => "Primary",
            FluidMode::Mixture => "Mixture",
            FluidMode::Anything => "Anything",
        }
    }
}

/// An amount and its maximum (P5).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Amount {
    pub amount: f32,
    pub max: f32,
    pub variable: bool,
}

/// The word that means "anything of this kind" in a name list.
const ANY_NAME: &str = "*";
/// Old item modes that are accepted and change nothing (P6).
const OLD_ITEM_MODES: [&str; 6] = [
    "useprop1",
    "useprop2",
    "keepprop1",
    "keepprop2",
    "prop1",
    "prop2",
];

/// One input line (P6), with the lines attached to it (P8).
#[derive(Debug, Clone, PartialEq)]
pub struct InputLine {
    /// The trimmed text, without a leading `-` or `+`.
    pub text: String,
    /// Position among all lines of the recipe, main and attached (`getRecipeLineIndex`).
    pub index: usize,
    pub resource: Resource,
    pub amount: Amount,
    /// Listed names as written (without a per-item amount), in order, repeats kept.
    pub names: Vec<String>,
    /// `*` was listed.
    pub lists_anything: bool,
    /// Item tags, lowercased and namespaced, distinct, in written order.
    pub tags: Vec<String>,
    pub fluid_categories: Vec<String>,
    pub flags: Vec<String>,
    pub item_mode: ItemMode,
    pub fluid_mode: FluidMode,
    pub mappers: Vec<String>,
    pub shaped_index: i32,
    pub attached: bool,
    pub consume_from: Option<Box<InputLine>>,
    pub create_to: Option<Box<OutputLine>>,
}

impl InputLine {
    /// L3: the line accepts any item (`*` on an item line; attached input lines always do, P8).
    pub fn accepts_any_item(&self) -> bool {
        self.attached || (self.resource == Resource::Item && self.lists_anything)
    }

    /// L3: `*` on a fluid line.
    pub fn accepts_any_fluid(&self) -> bool {
        self.resource == Resource::Fluid && self.lists_anything
    }

    /// L3: `*` on an energy line.
    pub fn accepts_any_energy(&self) -> bool {
        self.resource == Resource::Energy && self.lists_anything
    }

    /// Whether a flag is listed (names compare exactly).
    pub fn has_flag(&self, flag: &str) -> bool {
        self.flags.iter().any(|f| f == flag)
    }
}

/// What an item output line makes (P7).
#[derive(Debug, Clone, PartialEq)]
pub enum OutputResult {
    /// An output mapper of the recipe, by name.
    Mapper(String),
    /// One item, fluid or energy, by name as written.
    Named(String),
}

/// One output line (P7), with its attached `+` line (P8).
#[derive(Debug, Clone, PartialEq)]
pub struct OutputLine {
    pub text: String,
    pub index: usize,
    pub resource: Resource,
    pub amount: Amount,
    pub result: OutputResult,
    pub chance: f32,
    pub fluid_mode: FluidMode,
    pub flags: Vec<String>,
    pub shaped_index: i32,
    pub create_to: Option<Box<OutputLine>>,
}

/// A line that removes its recipe, with the reason.
pub type LineResult<T> = Result<T, String>;

/// P5: resource word and amount, then the rest of the words.
fn head_of_line(text: &str) -> LineResult<(Resource, Amount, Vec<&str>)> {
    let mut words = text.split_whitespace();
    let resource_word = words.next().unwrap_or("");
    let resource =
        Resource::of_word(resource_word).ok_or(format!("unknown resource word {resource_word}"))?;
    let amount_word = words.next().ok_or("a line needs an amount")?;
    Ok((resource, read_amount(amount_word)?, words.collect()))
}

/// P5: a number (below 0 becomes 0) or `variable[min:max]`.
fn read_amount(word: &str) -> LineResult<Amount> {
    if let Some(inner) = word
        .strip_prefix("variable[")
        .and_then(|w| w.strip_suffix(']'))
    {
        let (min, max) = inner
            .split_once(':')
            .ok_or("variable amount needs min:max")?;
        let (min, max) = (amount_number(min)?, amount_number(max)?);
        return Ok(Amount {
            amount: min,
            max,
            variable: true,
        });
    }
    let amount = amount_number(word)?;
    Ok(Amount {
        amount,
        max: amount,
        variable: false,
    })
}

fn amount_number(text: &str) -> LineResult<f32> {
    read_number(text)
        .map(|n| n.max(0.0))
        .ok_or(format!("amount {text} is not a number"))
}

/// The inside of `prefix[...]`, when the word has that form.
fn bracketed<'w>(word: &'w str, prefix: &str) -> Option<&'w str> {
    word.strip_prefix(prefix)?
        .strip_prefix('[')?
        .strip_suffix(']')
}

fn list_elements(inner: &str) -> impl Iterator<Item = &str> {
    inner.split(';').map(str::trim).filter(|e| !e.is_empty())
}

/// Reads one input line (P6). `attached` lines accept any item (P8).
pub fn read_input_line(text: &str, index: usize, attached: bool) -> LineResult<InputLine> {
    let (resource, amount, words) = head_of_line(text)?;
    let mut line = InputLine {
        text: text.to_owned(),
        index,
        resource,
        amount,
        names: Vec::new(),
        lists_anything: false,
        tags: Vec::new(),
        fluid_categories: Vec::new(),
        flags: Vec::new(),
        item_mode: ItemMode::Use,
        fluid_mode: FluidMode::Exact,
        mappers: Vec::new(),
        shaped_index: -1,
        attached,
        consume_from: None,
        create_to: None,
    };
    let mut per_item_amounts = Vec::new();
    for word in words {
        read_input_word(&mut line, word, &mut per_item_amounts)?;
    }
    apply_per_item_amounts(&mut line, &per_item_amounts);
    Ok(line)
}

fn read_input_word(line: &mut InputLine, word: &str, per_item: &mut Vec<f32>) -> LineResult<()> {
    if let Some(inner) = word.strip_prefix('[').and_then(|w| w.strip_suffix(']')) {
        add_names(line, inner, per_item);
    } else if let Some(inner) = bracketed(word, "tags") {
        if line.resource != Resource::Item {
            return Err("tags on a line that is not an item line".to_owned());
        }
        for tag in list_elements(inner).map(normalise_identifier) {
            if !line.tags.contains(&tag) {
                line.tags.push(tag);
            }
        }
    } else if let Some(inner) = bracketed(word, "categories") {
        if line.resource != Resource::Fluid {
            return Err("categories on a line that is not a fluid line".to_owned());
        }
        line.fluid_categories
            .extend(list_elements(inner).map(str::to_owned));
    } else if let Some(inner) = bracketed(word, "flags") {
        for flag in list_elements(inner) {
            if !is_input_flag(flag) {
                return Err(format!("unknown input flag {flag}"));
            }
            line.flags.push(flag.to_owned());
        }
    } else if let Some(mode) = word.strip_prefix("mode:") {
        set_input_mode(line, mode)?;
    } else if let Some(inner) = bracketed(word, "mappers") {
        line.mappers.extend(list_elements(inner).map(str::to_owned));
    } else if word == "overlayMapper" {
    } else if let Some(n) = word.strip_prefix("shapedIndex:") {
        line.shaped_index = read_integer(n).ok_or(format!("shaped index {n}"))?;
    } else {
        return Err(format!("unknown input word {word}"));
    }
    Ok(())
}

/// `[A;B;...]`: names, `*`, and `<n>:<Name>` with its own amount (P6, P10).
fn add_names(line: &mut InputLine, inner: &str, per_item: &mut Vec<f32>) {
    for element in list_elements(inner) {
        if element == ANY_NAME {
            line.lists_anything = true;
            continue;
        }
        let (amount, name) = match element.split_once(':') {
            Some((n, name)) if line.resource == Resource::Item => match read_number(n) {
                Some(n) => (n, name),
                None => (line.amount.amount, element),
            },
            _ => (line.amount.amount, element),
        };
        per_item.push(amount);
        line.names.push(name.to_owned());
    }
}

/// P10: several listed items with different own amounts make the line's amount 1.
fn apply_per_item_amounts(line: &mut InputLine, per_item: &[f32]) {
    let differ = per_item.windows(2).any(|w| w[0] != w[1]);
    if line.resource == Resource::Item && per_item.len() > 1 && !line.amount.variable && differ {
        line.amount.amount = 1.0;
        line.amount.max = 1.0;
    }
}

fn set_input_mode(line: &mut InputLine, mode: &str) -> LineResult<()> {
    let lower = mode.to_ascii_lowercase();
    match (line.resource, lower.as_str()) {
        (Resource::Item, "use") => line.item_mode = ItemMode::Use,
        (Resource::Item, "keep") => line.item_mode = ItemMode::Keep,
        (Resource::Item, "destroy") => line.item_mode = ItemMode::Destroy,
        (Resource::Item, old) if OLD_ITEM_MODES.contains(&old) => {}
        (Resource::Fluid, _) => line.fluid_mode = fluid_mode(&lower, true)?,
        (Resource::Energy, "keep") => line.item_mode = ItemMode::Keep,
        _ => return Err(format!("unknown mode {mode}")),
    }
    Ok(())
}

fn fluid_mode(lower: &str, mixture_allowed: bool) -> LineResult<FluidMode> {
    match lower {
        "exact" => Ok(FluidMode::Exact),
        "primary" => Ok(FluidMode::Primary),
        "mixture" if mixture_allowed => Ok(FluidMode::Mixture),
        "anything" => Ok(FluidMode::Anything),
        _ => Err(format!("unknown fluid mode {lower}")),
    }
}

/// Reads one output line (P7). `mapper_exists` says whether an output mapper of a name exists already.
pub fn read_output_line(
    text: &str,
    index: usize,
    mapper_exists: impl Fn(&str) -> bool,
) -> LineResult<OutputLine> {
    let (resource, amount, words) = head_of_line(text)?;
    let (result_word, rest) = words.split_first().ok_or("an output line needs a result")?;
    let result = match result_word.strip_prefix("mapper:") {
        Some(name) if resource == Resource::Item => {
            if !mapper_exists(name) {
                return Err(format!("output mapper {name} is not defined yet"));
            }
            OutputResult::Mapper(name.to_owned())
        }
        _ => OutputResult::Named((*result_word).to_owned()),
    };
    let mut line = OutputLine {
        text: text.to_owned(),
        index,
        resource,
        amount,
        result,
        chance: 1.0,
        fluid_mode: FluidMode::Exact,
        flags: Vec::new(),
        shaped_index: -1,
        create_to: None,
    };
    for word in rest {
        read_output_word(&mut line, word)?;
    }
    Ok(line)
}

fn read_output_word(line: &mut OutputLine, word: &str) -> LineResult<()> {
    if let Some(chance) = word.strip_prefix("chance:") {
        line.chance = read_number(chance)
            .ok_or(format!("chance {chance}"))?
            .clamp(0.0, 1.0);
    } else if let Some(mode) = word.strip_prefix("mode:") {
        if line.resource == Resource::Fluid {
            line.fluid_mode = fluid_mode(&mode.to_ascii_lowercase(), false)?;
        }
    } else if let Some(inner) = bracketed(word, "flags") {
        for flag in list_elements(inner) {
            if !is_output_flag(flag) {
                return Err(format!("unknown output flag {flag}"));
            }
            line.flags.push(flag.to_owned());
        }
    } else if let Some(n) = word.strip_prefix("shapedIndex:") {
        line.shaped_index = read_integer(n).ok_or(format!("shaped index {n}"))?;
    } else if word.starts_with("apply:") && line.resource == Resource::Energy {
    } else {
        return Err(format!("unknown output word {word}"));
    }
    Ok(())
}
