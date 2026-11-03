//! The `Resources` component: the item, fluid and energy slots of an entity (spec entity-components.md C9).
//! Lua cannot see its values; the lines are checked when the world starts.

use crate::items::{read_integer, read_number};
use crate::script::{Block, trim_script};

use super::crafting::RESOURCE_CHANNELS;

const GROUP_BLOCK: &str = "group";
/// C9: the group the component block's own entries belong to.
const OWN_GROUP: &str = "resources";
const LINE_MARK: char = '@';
const NULL_WORD: &str = "null";
const RESOURCE_TYPES: [&str; 4] = ["Item", "Fluid", "Energy", "Any"];
const RESOURCE_IO: [&str; 3] = ["Input", "Output", "Any"];
const RESOURCE_FLAGS: [&str; 2] = ["AutoDecay", "Temporary"];
const FLAG_SEPARATOR: char = ':';
/// C9: the piece counts of a blueprint line (the optional fifth piece of the short form is `StackAny`, not checked).
const SHORT_PIECE_COUNTS: [usize; 2] = [4, 5];
const LONG_PIECE_COUNT: usize = 7;

/// The lines of one group of resource blueprints.
#[derive(Debug, Clone, PartialEq)]
pub struct ResourceGroup {
    pub name: String,
    pub lines: Vec<String>,
}

/// C9: the blueprint lines of an entity, by group.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Resources {
    pub groups: Vec<ResourceGroup>,
}

impl Resources {
    /// C9: the block's own entries and the entries of `group <Name>` children are lines. A group name must not be
    /// blank. `internal` and `external` children are deprecated and ignored.
    pub fn apply_block(&mut self, block: &Block<'_>) -> Result<(), String> {
        self.add_entries(OWN_GROUP, block);
        for child in block.children().filter(|c| c.kind() == GROUP_BLOCK) {
            let name = child.name();
            if name.is_empty() {
                return Err("a resource group needs a name".to_owned());
            }
            self.add_entries(name, child);
        }
        Ok(())
    }

    fn group(&mut self, name: &str) -> &mut ResourceGroup {
        let at = self.groups.iter().position(|g| g.name == name);
        let at = at.unwrap_or_else(|| {
            self.groups.push(ResourceGroup {
                name: name.to_owned(),
                lines: Vec::new(),
            });
            self.groups.len() - 1
        });
        &mut self.groups[at]
    }

    /// C9: an entry counts only if its text contains `@`. The line is `key@value` when the entry has `=` with a
    /// key and a value, else `<group>_<index>@<text>` with the number of lines the group has so far.
    fn add_entries(&mut self, group_name: &str, block: &Block<'_>) {
        for raw in block.entries() {
            let text = trim_script(raw);
            if !text.contains(LINE_MARK) {
                continue;
            }
            let group = self.group(group_name);
            let line = match keyed_value(text) {
                Some((key, value)) => format!("{key}{LINE_MARK}{value}"),
                None => format!("{group_name}_{}{LINE_MARK}{text}", group.lines.len()),
            };
            group.lines.push(line);
        }
    }

    /// C9: checks every line; the first bad one is the error.
    pub fn check_lines(&self) -> Result<(), String> {
        self.groups
            .iter()
            .flat_map(|g| g.lines.iter())
            .try_for_each(|line| check_line(line))
    }
}

fn keyed_value(text: &str) -> Option<(&str, &str)> {
    let (key, value) = text.split_once('=')?;
    let (key, value) = (trim_script(key), trim_script(value));
    (!key.is_empty() && !value.is_empty()).then_some((key, value))
}

/// C9: `id@Type@IO@capacity[@StackAny]` or `id@Type@IO@capacity@filter@channel@flags`.
fn check_line(line: &str) -> Result<(), String> {
    let pieces: Vec<&str> = line.split(LINE_MARK).collect();
    if !SHORT_PIECE_COUNTS.contains(&pieces.len()) && pieces.len() != LONG_PIECE_COUNT {
        return Err(format!("resource line {line} has {} pieces", pieces.len()));
    }
    let (resource_type, io, capacity) = (pieces[1], pieces[2], pieces[3]);
    require_word(resource_type, &RESOURCE_TYPES, line)?;
    require_word(io, &RESOURCE_IO, line)?;
    let capacity_ok = if resource_type == "Item" {
        read_integer(capacity).is_some()
    } else {
        read_number(capacity).is_some()
    };
    if !capacity_ok {
        return Err(format!("resource line {line} has a bad capacity"));
    }
    if pieces.len() == LONG_PIECE_COUNT {
        check_channel(pieces[5], line)?;
        check_flags(pieces[6], line)?;
    }
    Ok(())
}

fn require_word(word: &str, allowed: &[&str], line: &str) -> Result<(), String> {
    if allowed.contains(&word) {
        Ok(())
    } else {
        Err(format!("resource line {line}: {word} is not allowed here"))
    }
}

fn check_channel(channel: &str, line: &str) -> Result<(), String> {
    if channel.eq_ignore_ascii_case(NULL_WORD) {
        return Ok(());
    }
    require_word(channel, &RESOURCE_CHANNELS, line)
}

fn check_flags(flags: &str, line: &str) -> Result<(), String> {
    if flags.eq_ignore_ascii_case(NULL_WORD) {
        return Ok(());
    }
    flags
        .split(FLAG_SEPARATOR)
        .try_for_each(|flag| require_word(flag, &RESOURCE_FLAGS, line))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::script::read_generic_block;

    fn resources(text: &str) -> Resources {
        let block = read_generic_block(text).unwrap();
        let mut resources = Resources::default();
        resources.apply_block(&block).unwrap();
        resources
    }

    #[test]
    fn group_entries_without_a_key_are_numbered_by_the_group() {
        let r = resources(
            "component Resources { group craft_inputs { Item@Input@20, Item@Input@1, } \
             group craft_outputs { Item@Output@1@StackAny, junk, } }",
        );
        assert_eq!(
            r.groups[0].lines,
            [
                "craft_inputs_0@Item@Input@20",
                "craft_inputs_1@Item@Input@1"
            ]
        );
        assert_eq!(
            r.groups[1].lines,
            ["craft_outputs_0@Item@Output@1@StackAny"]
        );
        assert!(r.check_lines().is_ok());
    }

    #[test]
    fn a_keyed_entry_and_the_blocks_own_entries_use_the_resources_group() {
        let r = resources("component Resources { slot = Fluid@Any@2.5, }");
        assert_eq!(r.groups[0].name, "resources");
        assert_eq!(r.groups[0].lines, ["slot@Fluid@Any@2.5"]);
        assert!(r.check_lines().is_ok());
    }

    #[test]
    fn lines_with_bad_words_counts_or_numbers_fail() {
        for line in [
            "Item@Input",
            "Thing@Input@1",
            "Item@Sideways@1",
            "Item@Input@1.5",
            "Item@Input@1@x@Channel_Red@AutoDecay:Nope",
            "Item@Input@1@x@Channel_Pink@null",
        ] {
            assert!(check_line(&format!("a@{line}")).is_err(), "{line}");
        }
        assert!(check_line("a@Item@Input@1@filter@Channel_Red@AutoDecay:Temporary").is_ok());
        assert!(check_line("a@Energy@Any@1.5@null@null@null").is_ok());
    }

    #[test]
    fn a_group_without_a_name_is_an_error() {
        let block = read_generic_block("component Resources { group { a@b, } }").unwrap();
        assert!(Resources::default().apply_block(&block).is_err());
    }
}
