//! Beard styles. spec: data.hair.styles.001 B1 to B3.

use super::hair::DEFAULT_HAIR_TEXTURE;
use super::merge::{append_all, merge_into};
use super::reading::{bool_field, children_named, int_field, last_text, text_list};
use super::text_order::equal_ignoring_case;
use crate::xml::{Element, parse_xml};

/// Where the beard styles are, below a source's root (F1).
pub const BEARD_STYLES_PATH: &str = "media/hairStyles/beardStyles.xml";
const BEARD_STYLES_ROOT: &str = "beardStyles";

/// B1: one beard style.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BeardStyle {
    pub name: String,
    pub model: Option<String>,
    pub texture: String,
    pub level: i32,
    pub trim_choices: Vec<String>,
    pub grow_reference: bool,
}

impl BeardStyle {
    /// B2: the style every list starts with: no name, no model (the "no beard" choice).
    pub fn none() -> BeardStyle {
        BeardStyle {
            name: String::new(),
            model: None,
            texture: DEFAULT_HAIR_TEXTURE.to_owned(),
            level: 0,
            trim_choices: Vec::new(),
            grow_reference: false,
        }
    }

    /// B1: reads one `style` element.
    pub fn read(element: &Element) -> BeardStyle {
        BeardStyle {
            name: last_text(element, "name").unwrap_or_default().to_owned(),
            model: last_text(element, "model").map(str::to_owned),
            texture: last_text(element, "texture")
                .map_or_else(|| DEFAULT_HAIR_TEXTURE.to_owned(), str::to_owned),
            level: int_field(element, "level", 0),
            trim_choices: text_list(element, "trimChoices"),
            grow_reference: bool_field(element, "growReference", false),
        }
    }

    /// H2: a model and a texture are present and not blank.
    pub fn is_valid(&self) -> bool {
        let model_ok = self.model.as_deref().is_some_and(|m| !m.trim().is_empty());
        model_ok && !self.texture.trim().is_empty()
    }
}

/// The beard styles: the extra first style, then the styles of the files.
#[derive(Debug, Clone)]
pub struct BeardStyles {
    styles: Vec<BeardStyle>,
}

impl Default for BeardStyles {
    fn default() -> BeardStyles {
        BeardStyles {
            styles: vec![BeardStyle::none()],
        }
    }
}

/// One beard styles file; `None` when it is not a beard styles file (X7).
pub fn read_beard_styles_file(text: &str) -> Option<Vec<BeardStyle>> {
    let root = parse_xml(text).ok()?;
    if root.tag != BEARD_STYLES_ROOT {
        return None;
    }
    Some(
        children_named(&root, "style")
            .map(BeardStyle::read)
            .collect(),
    )
}

impl BeardStyles {
    /// The game's own styles, kept as written.
    pub fn add_game_styles(&mut self, styles: Vec<BeardStyle>) {
        append_all(&mut self.styles, styles);
    }

    /// B2, L3: a mod's styles replace the style of the same name (ignoring case, the empty name finds the extra
    /// first style) or are appended.
    pub fn add_mod_styles(&mut self, styles: Vec<BeardStyle>) {
        merge_into(&mut self.styles, styles, |existing, incoming| {
            equal_ignoring_case(&existing.name, &incoming.name)
        });
    }

    pub fn styles(&self) -> &[BeardStyle] {
        &self.styles
    }

    /// B2: `FindStyle`: the first style whose name equals the asked name ignoring case.
    pub fn find(&self, name: &str) -> Option<&BeardStyle> {
        self.styles
            .iter()
            .find(|style| equal_ignoring_case(&style.name, name))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn styles(xml: &str) -> Vec<BeardStyle> {
        read_beard_styles_file(xml).unwrap()
    }

    #[test]
    fn the_list_starts_with_the_extra_style_which_the_empty_name_finds() {
        let mut beards = BeardStyles::default();
        beards.add_game_styles(styles("<beardStyles><style><name>Full</name><model>m</model><level>2</level></style></beardStyles>"));
        assert_eq!(beards.styles().len(), 2);
        let none = beards.find("").unwrap();
        assert!(!none.is_valid() && none.level == 0);
        assert_eq!(beards.find("FULL").unwrap().level, 2);
        assert!(beards.find("bald").is_none());
    }

    #[test]
    fn a_nameless_mod_style_replaces_the_extra_style_and_a_case_variant_keeps_its_spelling() {
        let mut beards = BeardStyles::default();
        beards.add_game_styles(styles(
            "<beardStyles><style><name>Chops</name></style></beardStyles>",
        ));
        beards.add_mod_styles(styles(
            "<beardStyles><style><model>m</model><level>5</level></style><style><name>chops</name></style></beardStyles>",
        ));
        let names: Vec<&str> = beards.styles().iter().map(|s| s.name.as_str()).collect();
        assert_eq!(names, ["", "chops"]);
        assert!(beards.styles()[0].is_valid());
        assert_eq!(beards.styles()[0].level, 5);
    }

    #[test]
    fn broken_or_foreign_files_are_not_beard_files() {
        assert!(read_beard_styles_file("<hairStyles/>").is_none());
        assert!(read_beard_styles_file("<beardStyles><style>").is_none());
    }
}
