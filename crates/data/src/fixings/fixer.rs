//! The item-and-skills text of a `Fixer` entry (spec fixing.md F5, F6, F8).

use crate::items::read_integer;
use crate::script::trim_script;

/// F5: the amount of an item a fixer uses when the text gives none.
const DEFAULT_USES: i32 = 1;
const USES_SEPARATOR: char = '=';
const SKILL_SEPARATOR: char = ';';

/// A skill level that makes a repair better (F6).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FixerSkill {
    /// The skill as written; never checked against the skills.
    pub skill_name: String,
    pub level: i32,
}

/// An item a repair uses up (F5), with the skills that improve the repair.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fixer {
    pub item: String,
    pub uses: i32,
    /// `None` when the entry had no `;`; `Some` and possibly empty otherwise (F6).
    pub skills: Option<Vec<FixerSkill>>,
}

/// F5: `<item>` or `<item>=<uses>`. The item is the text before the first `=` as it stands; the uses must be an
/// integer with no spaces. `None` for any other uses text.
pub fn read_item_and_uses(text: &str) -> Option<(String, i32)> {
    match text.split_once(USES_SEPARATOR) {
        None => Some((text.to_owned(), DEFAULT_USES)),
        Some((item, uses)) => Some((item.to_owned(), read_integer(uses)?)),
    }
}

/// F5, F6: a `Fixer` value. `None` when the uses, a skill level or a skill part without `=` is wrong.
pub fn read_fixer(value: &str) -> Option<Fixer> {
    let Some((first, skill_parts)) = value.split_once(SKILL_SEPARATOR) else {
        let (item, uses) = read_item_and_uses(value)?;
        return Some(Fixer {
            item,
            uses,
            skills: None,
        });
    };
    let (item, uses) = read_item_and_uses(trim_script(first))?;
    Some(Fixer {
        item,
        uses,
        skills: Some(read_skills(skill_parts)?),
    })
}

/// F6: `<skill>=<level>` parts; blank parts add nothing.
fn read_skills(parts: &str) -> Option<Vec<FixerSkill>> {
    let mut skills = Vec::new();
    for part in parts
        .split(SKILL_SEPARATOR)
        .filter(|p| !trim_script(p).is_empty())
    {
        let mut sides = part.split(USES_SEPARATOR);
        let skill_name = trim_script(sides.next().unwrap_or_default());
        let level = read_integer(trim_script(sides.next()?))?;
        skills.push(FixerSkill {
            skill_name: skill_name.to_owned(),
            level,
        });
    }
    Some(skills)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixer(item: &str, uses: i32, skills: Option<&[(&str, i32)]>) -> Option<Fixer> {
        Some(Fixer {
            item: item.to_owned(),
            uses,
            skills: skills.map(|list| {
                list.iter()
                    .map(|(name, level)| FixerSkill {
                        skill_name: (*name).to_owned(),
                        level: *level,
                    })
                    .collect()
            }),
        })
    }

    #[test]
    fn item_alone_uses_one_and_has_no_skill_list() {
        assert_eq!(read_fixer("Base.Hammer"), fixer("Base.Hammer", 1, None));
    }

    #[test]
    fn uses_must_be_an_integer_without_spaces() {
        assert_eq!(read_fixer("Base.Nails=3"), fixer("Base.Nails", 3, None));
        assert_eq!(read_fixer("Base.Nails=-2"), fixer("Base.Nails", -2, None));
        assert_eq!(read_fixer("Base.Nails = 3"), None);
        assert_eq!(read_fixer("Base.Nails=x"), None);
    }

    #[test]
    fn skills_are_read_after_the_first_semicolon() {
        assert_eq!(
            read_fixer("Base.Plank=2; Woodwork=3 ;Mechanics = 1"),
            fixer("Base.Plank", 2, Some(&[("Woodwork", 3), ("Mechanics", 1)]))
        );
    }

    #[test]
    fn blank_skill_parts_leave_an_empty_skill_list() {
        assert_eq!(read_fixer("Base.Plank;"), fixer("Base.Plank", 1, Some(&[])));
        assert_eq!(
            read_fixer("Base.Plank; ; "),
            fixer("Base.Plank", 1, Some(&[]))
        );
    }

    #[test]
    fn text_after_a_second_equals_in_a_skill_is_dropped() {
        assert_eq!(
            read_fixer("Base.Plank;Woodwork=2=3"),
            fixer("Base.Plank", 1, Some(&[("Woodwork", 2)]))
        );
    }

    #[test]
    fn bad_skill_parts_are_refused() {
        assert_eq!(read_fixer("Base.Plank;Woodwork"), None);
        assert_eq!(read_fixer("Base.Plank;Woodwork=x"), None);
        assert_eq!(read_fixer("Base.Plank;Woodwork="), None);
    }

    #[test]
    fn an_unknown_skill_name_is_kept_as_written() {
        assert_eq!(
            read_fixer("Base.Plank;ZzNoSuchSkill=1"),
            fixer("Base.Plank", 1, Some(&[("ZzNoSuchSkill", 1)]))
        );
    }
}
