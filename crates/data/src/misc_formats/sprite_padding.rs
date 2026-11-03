//! `SpritePaddingSettings.xml`: margins around floor sprites per zoom. spec: data.misc.formats.001 S1 to S3.
//!
//! Used only by the older floor renderer; the default renderer ignores the file.

use crate::xml::{Element, parse_xml};

const ZOOM_GROUPS: [&str; 3] = ["ZoomedIn", "NotZoomed", "ZoomedOut"];

/// The three groups of settings, each with one entry per zoom (zoomed in, normal, zoomed out).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SpritePadding {
    /// `(borderThickness, uvFraction)` of `IsoPadding`.
    pub iso: [(f64, f64); 3],
    /// `(up, down, left-right, uvFraction)` of `FloorDeDiamond`.
    pub floor: [(f64, f64, f64, f64); 3],
    /// `(up, down, left-right, uvFraction)` of `AttachedSprites`.
    pub attached: [(f64, f64, f64, f64); 3],
}

/// The built-in defaults used when the file is missing or unreadable (S3, source only).
pub fn default_sprite_padding() -> SpritePadding {
    SpritePadding {
        iso: [(1.0, 0.99), (1.0, 0.99), (2.0, 0.01)],
        floor: [
            (2.0, 1.0, 2.0, 0.01),
            (2.0, 1.0, 2.0, 0.01),
            (2.0, 0.0, 2.5, 0.0),
        ],
        attached: [
            (2.0, 1.0, 3.0, 0.01),
            (2.0, 1.0, 3.0, 0.01),
            (2.0, 0.0, 2.5, 0.0),
        ],
    }
}

/// S1, S3: reads the file; any problem gives the defaults.
pub fn read_sprite_padding(text: &str) -> SpritePadding {
    read_strict(text).unwrap_or_else(default_sprite_padding)
}

fn read_strict(text: &str) -> Option<SpritePadding> {
    let root = parse_xml(text).ok()?;
    let mut padding = SpritePadding::default();
    for (index, zoom) in ZOOM_GROUPS.iter().enumerate() {
        let iso = zoom_group(root.child("IsoPadding")?, zoom)?;
        padding.iso[index] = (number(iso, "borderThickness")?, number(iso, "uvFraction")?);
        padding.floor[index] = four(zoom_group(root.child("FloorDeDiamond")?, zoom)?)?;
        padding.attached[index] = four(zoom_group(root.child("AttachedSprites")?, zoom)?)?;
    }
    Some(padding)
}

fn zoom_group<'a>(group: &'a Element, zoom: &str) -> Option<&'a Element> {
    group.child(zoom)
}

fn number(element: &Element, tag: &str) -> Option<f64> {
    element.child(tag)?.text.trim().parse().ok()
}

fn four(element: &Element) -> Option<(f64, f64, f64, f64)> {
    Some((
        number(element, "borderThicknessUp")?,
        number(element, "borderThicknessDown")?,
        number(element, "borderThicknessLR")?,
        number(element, "uvFraction")?,
    ))
}

/// S2: the zoom group for a player zoom: below 1.0 zoomed in, exactly 1.0 normal, above 1.0 zoomed out.
pub fn zoom_group_index(zoom: f32) -> usize {
    if zoom < 1.0 {
        0
    } else if zoom == 1.0 {
        1
    } else {
        2
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zoom_picks_the_group() {
        assert_eq!(
            (
                zoom_group_index(0.5),
                zoom_group_index(1.0),
                zoom_group_index(2.0)
            ),
            (0, 1, 2)
        );
    }

    #[test]
    fn a_broken_file_gives_the_defaults() {
        assert_eq!(read_sprite_padding("<x"), default_sprite_padding());
        assert_eq!(
            read_sprite_padding("<FloorShaperDeDiamondSettings/>"),
            default_sprite_padding()
        );
    }
}
