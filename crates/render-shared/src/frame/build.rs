//! Making a [`Frame`] from a shot: the squares the window shows, their sprites in drawing order, and the atlas.

use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use super::atlas::{Atlas, AtlasEntry, AtlasError, AtlasRect};
use super::region::tiles_in_window;
use super::{Frame, KEY_RANGE, SpriteQuad, TileDraw};
use crate::projection::Camera;
use crate::scene::{SceneObjectKind, Shot};
use crate::sprites::{SpriteImage, SpriteLibrary};
use crate::world::vision::Viewpoint;
use crate::world::{WorldSource, plan_levels};

/// The highest level drawn (the tallest stock buildings have fewer levels).
const HIGHEST_DRAWN_LEVEL: i32 = 16;
/// Squares dark enough to be black are drawn with this light, and lit squares with the other.
const LIGHT_SEEN: f32 = 1.0;
const LIGHT_UNSEEN: f32 = 0.0;
/// Tile ids for the same-tile rule: 15 by 17 distinct values (1 to 255), repeated across the map.
const TILE_ID_COLUMNS: i32 = 15;
const TILE_ID_ROWS: i32 = 17;
/// Mixing a level into the id so tiles one level apart (whose frames overlap) differ.
const TILE_ID_LEVEL_MIX: i32 = 7;

/// What building the frame found, for the run's manifest.
#[derive(Debug, Clone, Default)]
pub struct FrameStats {
    /// Squares that had objects to draw.
    pub squares: usize,
    pub sprites_drawn: usize,
    /// Sprite names that have no image in the packs.
    pub missing_sprites: BTreeSet<String>,
    /// Scene objects that are in the draw list (extra tiles with an image).
    pub objects_drawn: usize,
    pub atlas_size: (u32, u32),
}

/// One square's sprite names, in drawing order.
struct SquareList {
    position: (i32, i32, i32),
    names: Vec<String>,
    /// How many of the names are scene objects (they count for the `objects_*` checks).
    scene_objects: Vec<String>,
}

type DrawOrder = (i32, i32, i32);

/// Builds the frame of a shot.
pub fn build_frame(
    shot: &Shot,
    camera: &Camera,
    world: &mut WorldSource,
    library: &mut SpriteLibrary,
) -> Result<(Frame, FrameStats), AtlasError> {
    let squares = gather_squares(shot, camera, world);
    library.load(
        squares
            .values()
            .flat_map(|s| s.names.iter().map(String::as_str)),
    );
    let mut stats = FrameStats {
        squares: squares.len(),
        ..FrameStats::default()
    };
    let view = viewpoint_of(shot);
    let placed = place_sprites(
        &squares,
        camera,
        library,
        &view,
        shot.lighting_is_off(),
        &mut stats,
    );
    stats.objects_drawn = count_drawn_objects(&squares, library);
    let (frame, atlas_size) = assemble(camera, placed)?;
    stats.atlas_size = atlas_size;
    stats.sprites_drawn = frame.draws.len();
    Ok((frame, stats))
}

fn viewpoint_of(shot: &Shot) -> Viewpoint {
    let (x, y) = shot.settings.player_position();
    Viewpoint {
        x,
        y,
        facing: shot.settings.facing,
    }
}

/// The squares to draw by painter's order (level, then back to front), with the scene's extra tiles appended to
/// the square objects they sit on.
fn gather_squares(
    shot: &Shot,
    camera: &Camera,
    world: &mut WorldSource,
) -> BTreeMap<DrawOrder, SquareList> {
    let s = &shot.settings;
    let plan = plan_levels(world, s.x, s.y, s.z);
    let mut squares = BTreeMap::new();
    for level in s.z.min(0)..=HIGHEST_DRAWN_LEVEL {
        let candidates = tiles_in_window(camera, level);
        for &(x, y, _) in &candidates {
            world.ensure_chunk_of(x, y);
        }
        for (x, y, z) in candidates {
            if !plan.draws(world, x, y, z) {
                continue;
            }
            if let Some(contents) = world.square_at(x, y, z) {
                let list = SquareList {
                    position: (x, y, z),
                    names: contents.sprite_names(),
                    scene_objects: Vec::new(),
                };
                squares.insert(draw_order(x, y, z), list);
            }
        }
    }
    for (x, y, z, sprite) in extra_tiles(shot) {
        let list = squares
            .entry(draw_order(x, y, z))
            .or_insert_with(|| SquareList {
                position: (x, y, z),
                names: Vec::new(),
                scene_objects: Vec::new(),
            });
        list.names.push(sprite.clone());
    }
    for object in &shot.objects {
        let SceneObjectKind::Tile { sprite } = &object.kind else {
            continue;
        };
        if let Some(list) = squares.get_mut(&draw_order(object.x, object.y, object.z)) {
            list.scene_objects.push(sprite.clone());
        }
    }
    squares
}

/// Level first, then back to front (smaller x + y first), then left to right.
fn draw_order(x: i32, y: i32, z: i32) -> DrawOrder {
    (z, x + y, x)
}

/// The scene's `tile` objects and the phase's tiles, as (x, y, z, sprite).
fn extra_tiles(shot: &Shot) -> Vec<(i32, i32, i32, String)> {
    let objects = shot.objects.iter().filter_map(|o| match &o.kind {
        SceneObjectKind::Tile { sprite } => Some((o.x, o.y, o.z, sprite.clone())),
        _ => None,
    });
    let phase_tiles = shot
        .extra_tiles
        .iter()
        .map(|t| (t.x, t.y, t.z, t.sprite.clone()));
    objects.chain(phase_tiles).collect()
}

/// How many of the scene's tile objects have an image.
fn count_drawn_objects(
    squares: &BTreeMap<DrawOrder, SquareList>,
    library: &SpriteLibrary,
) -> usize {
    squares
        .values()
        .flat_map(|s| &s.scene_objects)
        .filter(|name| library.get(name).is_some())
        .count()
}

/// A sprite placed in the window, before it gets an atlas position.
struct PlacedSprite {
    image: Rc<SpriteImage>,
    tile: (i32, i32, i32),
    first_in_tile: bool,
    rect: crate::projection::PixelRect,
    light: f32,
}

fn place_sprites(
    squares: &BTreeMap<DrawOrder, SquareList>,
    camera: &Camera,
    library: &SpriteLibrary,
    view: &Viewpoint,
    lighting_off: bool,
    stats: &mut FrameStats,
) -> Vec<PlacedSprite> {
    let mut placed = Vec::new();
    for square in squares.values() {
        let (x, y, z) = square.position;
        let corner = camera.exact_position(f64::from(x), f64::from(y), f64::from(z));
        // With lighting switched off the stock client still blacks out squares the player never saw, and which
        // squares those are depends on where the session looked before. We light every square then (open
        // question R-fullbright, `spec/render/lighting.md` Li5).
        let light = if lighting_off || view.sees_square(x, y) {
            LIGHT_SEEN
        } else {
            LIGHT_UNSEEN
        };
        let mut first = true;
        for name in &square.names {
            let Some(image) = library.get(name) else {
                stats.missing_sprites.insert(name.clone());
                continue;
            };
            let offset = (f64::from(image.offset.0), f64::from(image.offset.1));
            let size = (f64::from(image.width), f64::from(image.height));
            let rect = camera.sprite_rect(corner, offset, size);
            if !meets_window(&rect, camera) {
                continue;
            }
            placed.push(PlacedSprite {
                image,
                tile: square.position,
                first_in_tile: first,
                rect,
                light,
            });
            first = false;
        }
    }
    placed
}

fn meets_window(rect: &crate::projection::PixelRect, camera: &Camera) -> bool {
    rect.left < f64::from(camera.width)
        && rect.left + rect.width > 0.0
        && rect.top < f64::from(camera.height)
        && rect.top + rect.height > 0.0
}

/// Packs the atlas and makes the draws.
fn assemble(camera: &Camera, placed: Vec<PlacedSprite>) -> Result<(Frame, (u32, u32)), AtlasError> {
    let mut unique: Vec<&Rc<SpriteImage>> = Vec::new();
    let mut slot_of: BTreeMap<&str, usize> = BTreeMap::new();
    for sprite in &placed {
        slot_of
            .entry(sprite.image.name.as_str())
            .or_insert_with(|| {
                unique.push(&sprite.image);
                unique.len() - 1
            });
    }
    let entries: Vec<AtlasEntry<'_>> = unique
        .iter()
        .map(|i| AtlasEntry {
            width: i.width,
            height: i.height,
            rgba: &i.rgba,
            depth: i.depth.as_deref(),
        })
        .collect();
    let (atlas, rects) = Atlas::pack(&entries)?;
    let smallest_key = placed.iter().map(|p| tile_key(p.tile)).min().unwrap_or(0);
    let draws = placed
        .iter()
        .map(|p| {
            let rect = rects[slot_of[p.image.name.as_str()]];
            TileDraw {
                tile_id: tile_id(p.tile),
                first_in_tile: p.first_in_tile,
                quad: quad_of(p, rect, smallest_key),
            }
        })
        .collect();
    let size = (atlas.width, atlas.height);
    Ok((
        Frame {
            width: camera.width,
            height: camera.height,
            atlas,
            draws,
        },
        size,
    ))
}

fn quad_of(sprite: &PlacedSprite, atlas: AtlasRect, smallest_key: i32) -> SpriteQuad {
    let top_row = sprite.image.offset.1 as f32;
    let key = (tile_key(sprite.tile) - smallest_key) as f32;
    debug_assert!(
        key < KEY_RANGE,
        "depth keys of one frame must fit the key range"
    );
    SpriteQuad {
        rect: sprite.rect,
        atlas,
        frame_rows: (top_row, top_row + sprite.image.height as f32),
        tile_key: key,
        flat: sprite.image.depth.is_none(),
        light: sprite.light,
    }
}

/// spec draw-order.md O2: the tile's part of the depth key, `x + y + 2 z`.
fn tile_key((x, y, z): (i32, i32, i32)) -> i32 {
    x + y + 2 * z
}

/// A number from 1 to 255 that differs between tiles near each other on screen.
fn tile_id((x, y, z): (i32, i32, i32)) -> u8 {
    let column = (x + TILE_ID_LEVEL_MIX * z).rem_euclid(TILE_ID_COLUMNS);
    let row = (y + TILE_ID_LEVEL_MIX * z).rem_euclid(TILE_ID_ROWS);
    (1 + column + TILE_ID_COLUMNS * row) as u8
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_depth_key_adds_both_coordinates_and_two_per_level() {
        assert_eq!(tile_key((10, 20, 0)), 30);
        assert_eq!(tile_key((10, 20, 1)), 32);
    }

    #[test]
    fn neighbouring_tiles_get_different_ids_and_no_id_is_zero() {
        let mut seen = BTreeSet::new();
        for dx in 0..TILE_ID_COLUMNS {
            for dy in 0..TILE_ID_ROWS {
                let id = tile_id((100 + dx, 200 + dy, 0));
                assert_ne!(id, 0);
                seen.insert(id);
            }
        }
        assert_eq!(seen.len(), (TILE_ID_COLUMNS * TILE_ID_ROWS) as usize);
        assert_ne!(tile_id((100, 200, 0)), tile_id((100, 200, 1)));
    }

    #[test]
    fn back_tiles_are_drawn_before_front_tiles_and_levels_bottom_up() {
        assert!(draw_order(10, 10, 0) < draw_order(10, 11, 0));
        assert!(draw_order(10, 11, 0) < draw_order(11, 11, 0));
        assert!(draw_order(50, 50, 0) < draw_order(0, 0, 1));
    }
}
