//! Colours of UI skins and the game's system colour table (spec xui-skins.md K5, K14; system-colors.tsv).

use std::sync::OnceLock;

use crate::items::read_number;
use crate::script::trim_script;

use super::java_text::float_text;

/// K5: the piece that marks a colour written in 0 to 255 steps.
const RGB_MARKER: &str = "rgb";
/// K5: the divisor of a colour written in 0 to 255 steps.
const RGB_DIVISOR: f32 = 255.0;
const PIECE_SEPARATOR: char = ':';
/// K14: a colour variable needs at least this many pieces.
const MIN_VARIABLE_PIECES: usize = 3;
const SYSTEM_COLOR_TABLE: &str = include_str!("../../../../spec/data/system-colors.tsv");
/// The table row kind of the game's colour list (the other kind is the colour-blind palette).
const COLOR_ROW_KIND: &str = "color";

/// Red, green, blue and alpha, each 0 to 1.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Color {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl Color {
    /// K5: a new colour is black and opaque.
    pub const START: Color = Color {
        r: 0.0,
        g: 0.0,
        b: 0.0,
        a: 1.0,
    };

    /// What a colour variable shows when it has no value.
    pub const UNSET_SHOWN: Color = Color {
        r: 1.0,
        g: 1.0,
        b: 1.0,
        a: 1.0,
    };

    fn set_component(&mut self, index: usize, value: f32) {
        match index {
            0 => self.r = value,
            1 => self.g = value,
            2 => self.b = value,
            3 => self.a = value,
            _ => {}
        }
    }

    /// K5: the value is cut at `:`, each piece trimmed and read as a float, replacing the components from the left;
    /// pieces after the fourth are ignored. When the first piece is `rgb` (any case) the pieces after it are the
    /// components divided by 255. A piece that is not a float is an error.
    pub fn parse(value: &str) -> Result<Color, String> {
        let pieces: Vec<&str> = value.split(PIECE_SEPARATOR).map(trim_script).collect();
        let (scale, numbers) = match pieces.split_first() {
            Some((first, rest)) if pieces.len() > 1 && first.eq_ignore_ascii_case(RGB_MARKER) => {
                (RGB_DIVISOR, rest)
            }
            _ => (1.0, &pieces[..]),
        };
        let mut color = Color::START;
        for (index, piece) in numbers.iter().take(4).enumerate() {
            let number = read_number(piece)
                .ok_or_else(|| format!("colour piece {piece} is not a number"))?;
            color.set_component(index, if scale == 1.0 { number } else { number / scale });
        }
        Ok(color)
    }

    /// K14: like [`Color::parse`], but fewer than three pieces is an error.
    pub fn parse_for_variable(value: &str) -> Result<Color, String> {
        if value.split(PIECE_SEPARATOR).count() < MIN_VARIABLE_PIECES {
            return Err(format!("colour {value} has fewer than three pieces"));
        }
        Color::parse(value)
    }

    /// `r, g, b, a` as a colour variable shows its value.
    pub fn shown(&self) -> String {
        [self.r, self.g, self.b, self.a].map(float_text).join(", ")
    }

    /// The text of a colour in a map's printed form: `Color (r,g,b,a)`.
    pub fn map_text(&self) -> String {
        format!(
            "Color ({})",
            [self.r, self.g, self.b, self.a].map(float_text).join(",")
        )
    }
}

/// The game's named system colours (`Colors`), in the game's list order.
pub fn system_colors() -> &'static [(String, Color)] {
    static TABLE: OnceLock<Vec<(String, Color)>> = OnceLock::new();
    TABLE.get_or_init(|| {
        SYSTEM_COLOR_TABLE
            .lines()
            .filter(|line| !line.starts_with('#'))
            .filter_map(table_row)
            .collect()
    })
}

fn table_row(line: &str) -> Option<(String, Color)> {
    let columns: Vec<&str> = line.split('\t').collect();
    let [kind, name, r, g, b, a] = columns[..] else {
        return None;
    };
    (kind == COLOR_ROW_KIND).then_some(())?;
    let component = |text: &str| text.parse::<f32>().ok();
    let color = Color {
        r: component(r)?,
        g: component(g)?,
        b: component(b)?,
        a: component(a)?,
    };
    Some((name.to_owned(), color))
}

/// K14, K18: a system colour by name (compared exactly).
pub fn system_color(name: &str) -> Option<Color> {
    system_colors()
        .iter()
        .find(|(n, _)| n == name)
        .map(|(_, c)| *c)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pieces_replace_components_from_the_left() {
        assert_eq!(
            Color::parse("0.5 : 0.25"),
            Ok(Color {
                r: 0.5,
                g: 0.25,
                b: 0.0,
                a: 1.0
            })
        );
        assert_eq!(
            Color::parse("0.5"),
            Ok(Color {
                r: 0.5,
                g: 0.0,
                b: 0.0,
                a: 1.0
            })
        );
        assert_eq!(
            Color::parse("1:2:3:4:5"),
            Ok(Color {
                r: 1.0,
                g: 2.0,
                b: 3.0,
                a: 4.0
            })
        );
    }

    #[test]
    fn rgb_pieces_are_divided_by_255_and_missing_ones_keep_the_start_value() {
        let color = Color::parse("RGB : 255 : 51 : 0").unwrap();
        assert_eq!((color.r, color.g, color.b, color.a), (1.0, 0.2, 0.0, 1.0));
        assert_eq!(Color::parse("rgb:255:128:64:255:9").unwrap().a, 1.0);
    }

    #[test]
    fn a_piece_that_is_not_a_number_is_an_error() {
        assert!(Color::parse("1 : x").is_err());
        assert!(Color::parse("").is_err());
        assert!(Color::parse_for_variable("0.5 : 0.5").is_err());
        assert!(Color::parse_for_variable("0.5 : 0.5 : 0.5").is_ok());
    }

    #[test]
    fn colours_print_as_variables_and_as_map_entries() {
        let color = Color {
            r: 0.1,
            g: 0.2,
            b: 0.3,
            a: 1.0,
        };
        assert_eq!(color.shown(), "0.1, 0.2, 0.3, 1.0");
        assert_eq!(color.map_text(), "Color (0.1,0.2,0.3,1.0)");
    }

    #[test]
    fn the_system_table_has_the_basic_colours_in_list_order() {
        assert_eq!(system_colors()[0].0, "UI_Background");
        assert_eq!(
            system_color("Red"),
            Some(Color {
                r: 1.0,
                g: 0.0,
                b: 0.0,
                a: 1.0
            })
        );
        assert_eq!(system_color("red"), None);
        assert_eq!(system_color("Orange").map(|c| c.g), Some(0.647));
    }
}
