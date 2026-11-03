//! Style variables: the registry of variable names and types (spec xui-skins.md K13) and the value forms by type
//! (K14, K15).

use std::collections::HashMap;

use crate::items::read_number;
use crate::script::{Block, trim_script};

use super::color::{Color, system_color};
use super::java_text::double_text;

/// K15: the UI font names (exact case).
pub const UI_FONTS: [&str; 34] = [
    "Small",
    "Medium",
    "Large",
    "Massive",
    "MainMenu1",
    "MainMenu2",
    "Cred1",
    "Cred2",
    "NewSmall",
    "NewMedium",
    "NewLarge",
    "Code",
    "CodeSmall",
    "CodeMedium",
    "CodeLarge",
    "MediumNew",
    "AutoNormSmall",
    "AutoNormMedium",
    "AutoNormLarge",
    "Dialogue",
    "Intro",
    "Handwritten",
    "DebugConsole",
    "Title",
    "SdfRegular",
    "SdfBold",
    "SdfItalic",
    "SdfBoldItalic",
    "SdfOldRegular",
    "SdfOldBold",
    "SdfOldItalic",
    "SdfOldBoldItalic",
    "SdfRobertoSans",
    "SdfCaveat",
];
const FONT_PREFIX: &str = "UIFont.";
const LIST_SEPARATOR: char = ':';
/// What a variable with no value shows (everything but a colour).
const NO_VALUE_SHOWN: &str = "null";

/// K13: the type a variable name is registered under.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VariableType {
    String,
    StringList,
    TranslateString,
    Double,
    Boolean,
    FontType,
    Color,
    Texture,
}

impl VariableType {
    /// The registry's child block names, which are also the type names Lua shows.
    pub const ALL: [(&'static str, VariableType); 8] = [
        ("String", VariableType::String),
        ("StringList", VariableType::StringList),
        ("TranslateString", VariableType::TranslateString),
        ("Double", VariableType::Double),
        ("Boolean", VariableType::Boolean),
        ("FontType", VariableType::FontType),
        ("Color", VariableType::Color),
        ("Texture", VariableType::Texture),
    ];

    pub fn name(self) -> &'static str {
        Self::ALL
            .iter()
            .find(|(_, t)| *t == self)
            .map_or("", |(n, _)| n)
    }
}

/// K13: variable names with their types, read from the `xuiConfig` script.
#[derive(Debug, Clone, Default)]
pub struct VariableRegistry {
    types: HashMap<String, VariableType>,
}

impl VariableRegistry {
    /// K13: children named by type hold bare variable names. A name listed under two types is an error.
    pub fn apply_block(&mut self, block: &Block<'_>) -> Result<(), String> {
        for child in block.children() {
            let Some((_, var_type)) = VariableType::ALL.iter().find(|(n, _)| *n == child.kind())
            else {
                continue;
            };
            for name in child.entries().map(trim_script).filter(|n| !n.is_empty()) {
                match self.types.insert(name.to_owned(), *var_type) {
                    Some(earlier) if earlier != *var_type => {
                        return Err(format!("variable {name} is listed under two types"));
                    }
                    _ => {}
                }
            }
        }
        Ok(())
    }

    /// Adds the names of another registry (several `xuiConfig` scripts share one registry).
    pub fn merge(&mut self, other: &VariableRegistry) {
        self.types
            .extend(other.types.iter().map(|(n, t)| (n.clone(), *t)));
    }

    pub fn type_of(&self, name: &str) -> Option<VariableType> {
        self.types.get(name).copied()
    }

    pub fn len(&self) -> usize {
        self.types.len()
    }

    pub fn is_empty(&self) -> bool {
        self.types.is_empty()
    }
}

/// One variable of a style: its registered type and the text it was given (none when the pair was empty).
#[derive(Debug, Clone, PartialEq)]
pub struct StyleVariable {
    pub name: String,
    pub var_type: VariableType,
    pub text: Option<String>,
}

/// What colour names a colour variable can use.
pub struct ColorScope<'a> {
    pub skin_colors: &'a dyn Fn(&str) -> Option<Color>,
}

impl StyleVariable {
    /// K14: `getValueString` as Lua sees it.
    pub fn value_string(&self, scope: &ColorScope<'_>) -> String {
        let Some(text) = self.text.as_deref() else {
            return match self.var_type {
                VariableType::Color => Color::UNSET_SHOWN.shown(),
                _ => NO_VALUE_SHOWN.to_owned(),
            };
        };
        match self.var_type {
            VariableType::Boolean => text.eq_ignore_ascii_case("true").to_string(),
            VariableType::Double => read_double(text).map_or_else(|| "0.0".to_owned(), double_text),
            VariableType::FontType => text.strip_prefix(FONT_PREFIX).unwrap_or(text).to_owned(),
            VariableType::StringList => {
                let pieces: Vec<&str> = text.split(LIST_SEPARATOR).map(trim_script).collect();
                format!("[{}]", pieces.join(", "))
            }
            VariableType::Color => color_value(text, scope)
                .map_or_else(|| Color::UNSET_SHOWN.shown(), |color| color.shown()),
            _ => text.to_owned(),
        }
    }

    /// The colour of a colour variable (K14): a colour name of the skin, then a system colour name, then pieces.
    pub fn color(&self, scope: &ColorScope<'_>) -> Option<Color> {
        if self.var_type != VariableType::Color {
            return None;
        }
        self.text
            .as_deref()
            .and_then(|text| color_value(text, scope))
    }
}

fn color_value(text: &str, scope: &ColorScope<'_>) -> Option<Color> {
    (scope.skin_colors)(text)
        .or_else(|| system_color(text))
        .or_else(|| Color::parse_for_variable(text).ok())
}

/// K14: a decimal float with 64-bit precision (the same word forms as every number).
pub fn read_double(text: &str) -> Option<f64> {
    read_number(text)?;
    let unsigned = text.strip_prefix(['+', '-']).unwrap_or(text);
    let plain = text.strip_suffix(['f', 'F', 'd', 'D']).unwrap_or(text);
    if unsigned.starts_with("0x")
        || unsigned.starts_with("0X")
        || unsigned.ends_with("Infinity")
        || unsigned == "NaN"
    {
        return read_number(text).map(f64::from);
    }
    plain.parse().ok()
}

/// K15: a font name, optionally written `UIFont.<Name>`.
pub fn is_font(text: &str) -> bool {
    UI_FONTS.contains(&text.strip_prefix(FONT_PREFIX).unwrap_or(text))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::script::read_generic_block;

    fn variable(var_type: VariableType, text: Option<&str>) -> StyleVariable {
        StyleVariable {
            name: "v".into(),
            var_type,
            text: text.map(str::to_owned),
        }
    }

    fn shown(var_type: VariableType, text: Option<&str>) -> String {
        let none = |_: &str| None;
        variable(var_type, text).value_string(&ColorScope { skin_colors: &none })
    }

    #[test]
    fn values_show_by_type() {
        assert_eq!(shown(VariableType::Boolean, Some("TRUE")), "true");
        assert_eq!(shown(VariableType::Boolean, Some("yes")), "false");
        assert_eq!(shown(VariableType::Double, Some("150")), "150.0");
        assert_eq!(shown(VariableType::Double, Some("0.35")), "0.35");
        assert_eq!(
            shown(VariableType::FontType, Some("UIFont.Medium")),
            "Medium"
        );
        assert_eq!(
            shown(VariableType::StringList, Some("a : b:c")),
            "[a, b, c]"
        );
        assert_eq!(shown(VariableType::String, Some("x")), "x");
        assert_eq!(shown(VariableType::Texture, None), "null");
        assert_eq!(shown(VariableType::Color, None), "1.0, 1.0, 1.0, 1.0");
    }

    #[test]
    fn colours_come_from_the_skin_then_the_system_table_then_pieces() {
        let skin = |name: &str| {
            (name == "C_Mine").then_some(Color {
                r: 0.5,
                g: 0.5,
                b: 0.5,
                a: 1.0,
            })
        };
        let scope = ColorScope { skin_colors: &skin };
        let shown = |text: &str| variable(VariableType::Color, Some(text)).value_string(&scope);
        assert_eq!(shown("C_Mine"), "0.5, 0.5, 0.5, 1.0");
        assert_eq!(shown("Red"), "1.0, 0.0, 0.0, 1.0");
        assert_eq!(shown("0.25 : 0.5 : 0.75"), "0.25, 0.5, 0.75, 1.0");
        assert_eq!(shown("rgb : 255 : 0 : 0"), "1.0, 0.0, 0.0, 1.0");
        // Failing all three leaves the variable without a value.
        assert_eq!(shown("nonsense"), "1.0, 1.0, 1.0, 1.0");
        assert_eq!(shown("0.5 : 0.5"), "1.0, 1.0, 1.0, 1.0");
    }

    #[test]
    fn doubles_read_the_same_forms_as_numbers_with_double_precision() {
        assert_eq!(read_double("0.1"), Some(0.1));
        assert_eq!(read_double("1.5d"), Some(1.5));
        assert_eq!(read_double("-2"), Some(-2.0));
        assert_eq!(read_double("abc"), None);
    }

    #[test]
    fn the_registry_reads_types_and_refuses_a_name_under_two_types() {
        let block = read_generic_block(
            "xuiConfig P { String { styleBar, styleButton, } Double { width, } }",
        )
        .unwrap();
        let mut registry = VariableRegistry::default();
        registry.apply_block(&block).unwrap();
        assert_eq!(registry.type_of("width"), Some(VariableType::Double));
        assert_eq!(registry.type_of("styleBar"), Some(VariableType::String));
        assert_eq!(registry.type_of("nothing"), None);
        let twice = read_generic_block("xuiConfig P { String { a, } Double { a, } }").unwrap();
        assert!(VariableRegistry::default().apply_block(&twice).is_err());
    }

    #[test]
    fn fonts_may_carry_the_prefix() {
        assert!(is_font("Small") && is_font("UIFont.SdfCaveat"));
        assert!(!is_font("small") && !is_font("Huge"));
    }
}
