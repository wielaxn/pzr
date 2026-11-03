//! The object lists of the squares around the player (a pzr extension next to the sidecar, `<stem>.squares.json`):
//! for every square of the scene's `vis` request that exists, the sprites of its objects in list order. It lets a
//! harness check the world the renderer built against the stock visibility listing without needing the stock's
//! light and flags.

use serde_json::{Value, json};

use crate::scene::Shot;
use crate::world::WorldSource;

/// The format tag of the squares file.
pub const SQUARES_FORMAT: &str = "pzr-squares/1";
/// Attached sprites follow their object's shown sprite, joined with this character.
const ATTACHED_JOIN: &str = "+";
const OBJECT_JOIN: &str = "|";

/// The squares file of a shot, `None` when the scene has no `vis` request.
pub fn squares_json(shot: &Shot, world: &mut WorldSource) -> Option<Value> {
    let vis = shot.vis?;
    let s = &shot.settings;
    let mut rows = Vec::new();
    for z in vis.lowest_level..=vis.highest_level {
        for dx in -vis.radius..=vis.radius {
            for dy in -vis.radius..=vis.radius {
                let (x, y) = (s.x + dx, s.y + dy);
                world.ensure_chunk_of(x, y);
                if let Some(square) = world.square_at(x, y, z) {
                    rows.push(json!([x, y, z, object_text(&square)]));
                }
            }
        }
    }
    Some(
        json!({"format": SQUARES_FORMAT, "scene": shot.shot_name, "fields": ["x", "y", "z", "objects"], "squares": rows}),
    )
}

fn object_text(square: &crate::world::SquareContents) -> String {
    square
        .objects
        .iter()
        .map(|o| {
            std::iter::once(o.shown.as_str())
                .chain(o.attached.iter().map(String::as_str))
                .collect::<Vec<_>>()
                .join(ATTACHED_JOIN)
        })
        .collect::<Vec<_>>()
        .join(OBJECT_JOIN)
}
