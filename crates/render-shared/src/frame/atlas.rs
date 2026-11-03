//! One atlas holding the colour and the depth of every sprite a frame draws.

use std::fmt;

/// Pixels of clamped border around each sprite, so scaled sampling does not pick up a neighbour.
pub const ATLAS_PADDING: u32 = 1;
const ATLAS_WIDTH: u32 = 4096;
const ATLAS_MAX_HEIGHT: u32 = 8192;
const RGBA_BYTES: usize = 4;

/// A sprite's place in the atlas, in texels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AtlasRect {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

/// The sprites do not fit one atlas.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AtlasError {
    pub needed_height: u32,
}

impl fmt::Display for AtlasError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "the sprites need an atlas {} texels tall, more than {ATLAS_MAX_HEIGHT}",
            self.needed_height
        )
    }
}

impl std::error::Error for AtlasError {}

/// Colour (RGBA, straight alpha) and depth (one level per texel) side by side at the same texel positions.
#[derive(Debug, Clone)]
pub struct Atlas {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
    pub depth: Vec<u8>,
}

/// A sprite to place: its size and pixels.
pub struct AtlasEntry<'a> {
    pub width: u32,
    pub height: u32,
    pub rgba: &'a [u8],
    pub depth: Option<&'a [u8]>,
}

impl Atlas {
    /// Packs the entries in rows (tallest first) and returns the atlas with each entry's rect, in entry order.
    pub fn pack(entries: &[AtlasEntry<'_>]) -> Result<(Atlas, Vec<AtlasRect>), AtlasError> {
        let rects = place_in_rows(entries)?;
        let height = rects
            .iter()
            .map(|r| r.y + r.height + ATLAS_PADDING)
            .max()
            .unwrap_or(1)
            .next_power_of_two();
        let mut atlas = Atlas {
            width: ATLAS_WIDTH,
            height,
            rgba: vec![0; (ATLAS_WIDTH * height) as usize * RGBA_BYTES],
            depth: vec![0; (ATLAS_WIDTH * height) as usize],
        };
        for (entry, rect) in entries.iter().zip(&rects) {
            atlas.paint(entry, rect);
        }
        Ok((atlas, rects))
    }

    /// Copies a sprite in and extends its edge colour one texel outward, fully transparent.
    fn paint(&mut self, entry: &AtlasEntry<'_>, rect: &AtlasRect) {
        let (w, h) = (entry.width as i64, entry.height as i64);
        let pad = i64::from(ATLAS_PADDING);
        for row in -pad..h + pad {
            for column in -pad..w + pad {
                let source = (row.clamp(0, h - 1) * w + column.clamp(0, w - 1)) as usize;
                let inside = (0..h).contains(&row) && (0..w).contains(&column);
                let target = ((i64::from(rect.y) + row) * i64::from(self.width)
                    + i64::from(rect.x)
                    + column) as usize;
                let mut pixel = [0u8; RGBA_BYTES];
                pixel.copy_from_slice(&entry.rgba[source * RGBA_BYTES..(source + 1) * RGBA_BYTES]);
                if !inside {
                    pixel[3] = 0;
                }
                self.rgba[target * RGBA_BYTES..(target + 1) * RGBA_BYTES].copy_from_slice(&pixel);
                if let (true, Some(depth)) = (inside, entry.depth) {
                    self.depth[target] = depth[source];
                }
            }
        }
    }
}

/// Shelf packing: sprites sorted by height, placed left to right, a new row when the width is used up.
fn place_in_rows(entries: &[AtlasEntry<'_>]) -> Result<Vec<AtlasRect>, AtlasError> {
    let mut order: Vec<usize> = (0..entries.len()).collect();
    order.sort_by_key(|&i| std::cmp::Reverse(entries[i].height));
    let mut rects = vec![
        AtlasRect {
            x: 0,
            y: 0,
            width: 0,
            height: 0
        };
        entries.len()
    ];
    let (mut x, mut y, mut row_height) = (ATLAS_PADDING, ATLAS_PADDING, 0);
    for i in order {
        let (w, h) = (entries[i].width, entries[i].height);
        if x + w + ATLAS_PADDING > ATLAS_WIDTH {
            x = ATLAS_PADDING;
            y += row_height + ATLAS_PADDING * 2;
            row_height = 0;
        }
        rects[i] = AtlasRect {
            x,
            y,
            width: w,
            height: h,
        };
        x += w + ATLAS_PADDING * 2;
        row_height = row_height.max(h);
    }
    let needed = y + row_height + ATLAS_PADDING;
    if needed > ATLAS_MAX_HEIGHT {
        Err(AtlasError {
            needed_height: needed,
        })
    } else {
        Ok(rects)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn solid(width: u32, height: u32, rgba: [u8; 4]) -> Vec<u8> {
        rgba.iter()
            .copied()
            .cycle()
            .take((width * height) as usize * RGBA_BYTES)
            .collect()
    }

    #[test]
    fn sprites_do_not_overlap_and_keep_their_pixels() {
        let red = solid(3, 2, [255, 0, 0, 255]);
        let blue = solid(2, 4, [0, 0, 255, 255]);
        let depth = vec![9u8; 8];
        let entries = [
            AtlasEntry {
                width: 3,
                height: 2,
                rgba: &red,
                depth: None,
            },
            AtlasEntry {
                width: 2,
                height: 4,
                rgba: &blue,
                depth: Some(&depth),
            },
        ];
        let (atlas, rects) = Atlas::pack(&entries).unwrap();
        let texel = |x: u32, y: u32| {
            (
                (y * atlas.width + x) as usize,
                (y * atlas.width + x) as usize * 4,
            )
        };
        let (_, red_at) = texel(rects[0].x, rects[0].y);
        assert_eq!(atlas.rgba[red_at..red_at + 4], [255, 0, 0, 255]);
        let (blue_depth, blue_at) = texel(rects[1].x + 1, rects[1].y + 3);
        assert_eq!(atlas.rgba[blue_at..blue_at + 4], [0, 0, 255, 255]);
        assert_eq!(atlas.depth[blue_depth], 9);
        let apart = rects[0].x + rects[0].width < rects[1].x
            || rects[1].x + rects[1].width < rects[0].x
            || rects[0].y + rects[0].height < rects[1].y
            || rects[1].y + rects[1].height < rects[0].y;
        assert!(apart);
    }

    #[test]
    fn the_border_repeats_the_edge_colour_without_alpha() {
        let green = solid(2, 2, [0, 200, 0, 255]);
        let (atlas, rects) = Atlas::pack(&[AtlasEntry {
            width: 2,
            height: 2,
            rgba: &green,
            depth: None,
        }])
        .unwrap();
        let at = ((rects[0].y * atlas.width + rects[0].x - 1) as usize) * 4;
        assert_eq!(atlas.rgba[at..at + 4], [0, 200, 0, 0]);
    }

    #[test]
    fn too_many_big_sprites_are_an_error_not_a_panic() {
        let big = solid(4000, 1000, [1, 2, 3, 255]);
        let entries: Vec<_> = (0..9)
            .map(|_| AtlasEntry {
                width: 4000,
                height: 1000,
                rgba: &big,
                depth: None,
            })
            .collect();
        assert!(Atlas::pack(&entries).is_err());
    }
}
