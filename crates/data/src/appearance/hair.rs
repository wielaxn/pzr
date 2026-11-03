//! Hair styles. spec: data.hair.styles.001 H1 to H7.

use super::merge::{append_all, merge_into};
use super::reading::{bool_field, children_named, int_field, last_text, text_list};
use super::text_order::equal_ignoring_case;
use crate::xml::{Element, parse_xml};

/// Where the hair styles are, below a source's root (F1).
pub const HAIR_STYLES_PATH: &str = "media/hairStyles/hairStyles.xml";
const HAIR_STYLES_ROOT: &str = "hairStyles";
const FEMALE_STYLE_TAG: &str = "female";
const MALE_STYLE_TAG: &str = "male";
/// H1: the texture of a style that names none.
pub const DEFAULT_HAIR_TEXTURE: &str = "F_Hair_White";
/// H6: the name an empty search finds when no style has an empty name.
const BALD_NAME: &str = "bald";
/// H5: hat categories under which no hair is shown.
const NO_HAIR_CATEGORIES: [&str; 2] = ["nohair", "nohairnobeard"];

/// H1: an `alternate` element: the style shown under a hat of a category.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HairAlternate {
    pub category: Option<String>,
    pub style: Option<String>,
}

/// H1: one hair style.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HairStyle {
    pub name: String,
    pub model: Option<String>,
    pub texture: String,
    pub alternates: Vec<HairAlternate>,
    pub level: i32,
    pub trim_choices: Vec<String>,
    pub grow_reference: bool,
    pub attached_hair: bool,
    pub no_choose: bool,
}

impl HairStyle {
    /// H1: reads one `female` or `male` element.
    pub fn read(element: &Element) -> HairStyle {
        HairStyle {
            name: last_text(element, "name").unwrap_or_default().to_owned(),
            model: last_text(element, "model").map(str::to_owned),
            texture: last_text(element, "texture")
                .map_or_else(|| DEFAULT_HAIR_TEXTURE.to_owned(), str::to_owned),
            alternates: children_named(element, "alternate")
                .map(|alternate| HairAlternate {
                    category: alternate.attribute("category").map(str::to_owned),
                    style: alternate.attribute("style").map(str::to_owned),
                })
                .collect(),
            level: int_field(element, "level", 0),
            trim_choices: text_list(element, "trimChoices"),
            grow_reference: bool_field(element, "growReference", false),
            attached_hair: bool_field(element, "attachedHair", false),
            no_choose: bool_field(element, "noChoose", false),
        }
    }

    /// H2: a model and a texture are present and not blank.
    pub fn is_valid(&self) -> bool {
        let model_ok = self.model.as_deref().is_some_and(|m| !m.trim().is_empty());
        model_ok && !self.texture.trim().is_empty()
    }

    /// H3: the style worn under a hat of the category: the first alternate whose category equals it ignoring
    /// case, else the style's own name.
    pub fn alternate(&self, category: &str) -> &str {
        self.alternates
            .iter()
            .find_map(|alternate| {
                let own_category = alternate.category.as_deref()?;
                let style = alternate.style.as_deref()?;
                equal_ignoring_case(own_category, category).then_some(style)
            })
            .unwrap_or(&self.name)
    }
}

/// H4: the female and male lists, which are independent.
#[derive(Debug, Clone, Default)]
pub struct HairStyles {
    pub female: Vec<HairStyle>,
    pub male: Vec<HairStyle>,
}

/// The sex of a list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sex {
    Female,
    Male,
}

/// One hair styles file read into both lists; `None` when it is not a hair styles file (X7).
pub fn read_hair_styles_file(text: &str) -> Option<HairStyles> {
    let root = parse_xml(text).ok()?;
    if root.tag != HAIR_STYLES_ROOT {
        return None;
    }
    let read_all = |tag: &str| children_named(&root, tag).map(HairStyle::read).collect();
    Some(HairStyles {
        female: read_all(FEMALE_STYLE_TAG),
        male: read_all(MALE_STYLE_TAG),
    })
}

/// H6: the first style whose name equals the asked name ignoring case, or (for the empty name) is `bald`.
pub fn find_style<'s>(styles: &'s [HairStyle], name: &str) -> Option<&'s HairStyle> {
    styles.iter().find(|style| matches_name(&style.name, name))
}

fn matches_name(style_name: &str, asked: &str) -> bool {
    equal_ignoring_case(style_name, asked)
        || (asked.is_empty() && equal_ignoring_case(style_name, BALD_NAME))
}

impl HairStyles {
    /// The game's own styles, kept as written.
    pub fn add_game_styles(&mut self, file: HairStyles) {
        append_all(&mut self.female, file.female);
        append_all(&mut self.male, file.male);
    }

    /// H7, L3: a mod's styles replace the style the lookup of H6 finds, or are appended.
    pub fn add_mod_styles(&mut self, file: HairStyles) {
        let same_key = |existing: &HairStyle, incoming: &HairStyle| {
            matches_name(&existing.name, &incoming.name)
        };
        merge_into(&mut self.female, file.female, same_key);
        merge_into(&mut self.male, file.male, same_key);
    }

    pub fn list(&self, sex: Sex) -> &[HairStyle] {
        match sex {
            Sex::Female => &self.female,
            Sex::Male => &self.male,
        }
    }

    /// H6: `FindFemaleStyle` and `FindMaleStyle`.
    pub fn find(&self, sex: Sex, name: &str) -> Option<&HairStyle> {
        find_style(self.list(sex), name)
    }

    /// H5: the style shown under a hat of the category. Nothing under `nohair` and `nohairnobeard`; otherwise the
    /// style named by the alternate, looked up in the style's own list (nothing when it is not there). A style in
    /// neither list is returned unchanged.
    pub fn alternate_for_hat<'s>(
        &'s self,
        style: &'s HairStyle,
        category: &str,
    ) -> Option<&'s HairStyle> {
        if NO_HAIR_CATEGORIES
            .iter()
            .any(|no_hair| equal_ignoring_case(category, no_hair))
        {
            return None;
        }
        let Some(sex) = self.sex_of(style) else {
            return Some(style);
        };
        self.find(sex, style.alternate(category))
    }

    fn sex_of(&self, style: &HairStyle) -> Option<Sex> {
        let is_in =
            |list: &[HairStyle]| list.iter().any(|candidate| std::ptr::eq(candidate, style));
        if is_in(&self.female) {
            Some(Sex::Female)
        } else if is_in(&self.male) {
            Some(Sex::Male)
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(xml: &str) -> HairStyles {
        read_hair_styles_file(xml).unwrap()
    }

    fn names(styles: &[HairStyle]) -> Vec<&str> {
        styles.iter().map(|s| s.name.as_str()).collect()
    }

    #[test]
    fn a_style_is_read_with_defaults_last_values_and_bad_numbers_as_zero() {
        let styles = file(
            "<hairStyles><male><name>A</name><name>B</name><model>m</model><level>abc</level>\
             <trimChoices>t1</trimChoices><trimChoices>t2</trimChoices><noChoose>yes</noChoose>\
             <attachedHair>1</attachedHair><alternate category='Hat' style='H'/></male></hairStyles>",
        );
        let style = &styles.male[0];
        assert_eq!(style.name, "B");
        assert_eq!(
            (style.level, style.texture.as_str()),
            (0, DEFAULT_HAIR_TEXTURE)
        );
        assert_eq!(style.trim_choices, ["t1", "t2"]);
        assert!(style.attached_hair && !style.no_choose && !style.grow_reference);
        assert!(style.is_valid());
    }

    #[test]
    fn validity_needs_a_model_and_a_texture_that_are_not_blank() {
        let validity = |body: &str| {
            file(&format!("<hairStyles><male>{body}</male></hairStyles>")).male[0].is_valid()
        };
        assert!(validity("<model>m</model>"));
        assert!(!validity(""));
        assert!(!validity("<model> </model>"));
        assert!(!validity("<model>m</model><texture> </texture>"));
        assert!(!validity("<model/>"));
    }

    #[test]
    fn the_alternate_of_a_category_ignores_case_and_falls_back_to_the_own_name() {
        let styles = file(
            "<hairStyles><male><name>Own</name><alternate category='GROUP01' style='First'/>\
             <alternate category='group01' style='Second'/><alternate style='NoCategory'/></male></hairStyles>",
        );
        let style = &styles.male[0];
        assert_eq!(style.alternate("Group01"), "First");
        assert_eq!(style.alternate("other"), "Own");
        assert_eq!(style.alternate(""), "Own");
    }

    #[test]
    fn the_empty_name_finds_bald_and_a_blank_name_finds_nothing() {
        let styles = file(
            "<hairStyles><male><name>Bald</name></male><male><name>Picard</name></male></hairStyles>",
        );
        assert_eq!(styles.find(Sex::Male, "").unwrap().name, "Bald");
        assert_eq!(styles.find(Sex::Male, "BALD").unwrap().name, "Bald");
        assert_eq!(styles.find(Sex::Male, "picard").unwrap().name, "Picard");
        assert!(styles.find(Sex::Male, " ").is_none());
        assert!(styles.find(Sex::Female, "Picard").is_none());
    }

    #[test]
    fn a_nameless_mod_style_replaces_bald_and_a_case_variant_replaces_in_place() {
        let mut styles = HairStyles::default();
        styles.add_game_styles(file("<hairStyles><male><name>Bald</name></male><male><name>Picard</name></male></hairStyles>"));
        styles.add_mod_styles(file("<hairStyles><male><model>x</model></male><male><name>picard</name></male><male><name>New</name></male></hairStyles>"));
        assert_eq!(names(&styles.male), ["", "picard", "New"]);
        assert_eq!(
            styles.find(Sex::Male, "").unwrap().model.as_deref(),
            Some("x")
        );
    }

    #[test]
    fn hats_replace_or_remove_the_hair() {
        let mut styles = HairStyles::default();
        styles.add_game_styles(file(
            "<hairStyles><male><name>Recede</name><alternate category='default' style='Hat'/></male>\
             <male><name>Hat</name></male></hairStyles>",
        ));
        let recede = &styles.male[0];
        assert_eq!(
            styles.alternate_for_hat(recede, "default").unwrap().name,
            "Hat"
        );
        assert_eq!(
            styles.alternate_for_hat(recede, "Group01").unwrap().name,
            "Recede"
        );
        assert!(styles.alternate_for_hat(recede, "NoHair").is_none());
        assert!(styles.alternate_for_hat(recede, "NOHAIRNOBEARD").is_none());
        let stranger = file("<hairStyles><male><name>X</name></male></hairStyles>");
        assert_eq!(
            styles
                .alternate_for_hat(&stranger.male[0], "default")
                .unwrap()
                .name,
            "X"
        );
        let dangling = file(
            "<hairStyles><male><name>Y</name><alternate category='c' style='Nowhere'/></male></hairStyles>",
        );
        let mut with_dangling = HairStyles::default();
        with_dangling.add_game_styles(dangling);
        let y = &with_dangling.male[0];
        assert!(with_dangling.alternate_for_hat(y, "c").is_none());
    }

    #[test]
    fn files_with_another_root_or_broken_text_are_not_hair_files() {
        assert!(read_hair_styles_file("<hairstyles/>").is_none());
        assert!(read_hair_styles_file("<hairStyles><male>").is_none());
        assert!(read_hair_styles_file("").is_none());
    }
}
