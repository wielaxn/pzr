//! The values Lua reads from a sprite (spec tile-definitions.md G1 to G6).

use super::sprite::Sprite;

/// G3: the facing names.
const DIRECTIONS: [&str; 4] = ["N", "S", "W", "E"];
/// G3: the fascia edge names seen in the stock files.
const FASCIA_EDGES: [&str; 12] = [
    "West",
    "North",
    "East",
    "South",
    "NorthWestCorner",
    "NorthEastCorner",
    "SouthWestCorner",
    "SouthEastCorner",
    "NorthAndWest",
    "NorthAndEast",
    "SouthAndWest",
    "SouthAndEast",
];
/// G4 bounds.
const SURFACE_RANGE: std::ops::RangeInclusive<i32> = 0..=127;
const SLOPED_HEIGHT_RANGE: std::ops::RangeInclusive<i32> = 0..=100;
/// G5: flags any of which mean the sprite should collide.
const COLLISION_FLAGS: [&str; 7] = [
    "solid",
    "solidtrans",
    "WallN",
    "WallNW",
    "WallW",
    "collideN",
    "collideW",
];
/// G5: the id the sheet number has when the name has no `_`.
const NO_SHEET_ID: i32 = -1;

/// G1: `isMoveWithWind`.
pub fn moves_with_wind(sprite: &Sprite) -> bool {
    sprite.property("MoveWithWind").is_some()
}

/// G5: the integer after the last `_` of the name; `Err` when that part is not a number (Lua gets an error).
pub fn sheet_grid_id(name: &str) -> Result<i32, String> {
    match name.rsplit_once('_') {
        None => Ok(NO_SHEET_ID),
        Some((_, last)) => last.parse().map_err(|_| format!("{last} is not a number")),
    }
}

/// G3: `getFacing`.
pub fn facing(sprite: &Sprite) -> Option<&'static str> {
    let facing = sprite.property("Facing")?;
    DIRECTIONS.iter().copied().find(|d| *d == facing)
}

/// G3: `getFasciaEdge`.
pub fn fascia_edge(sprite: &Sprite) -> Option<&'static str> {
    let edge = sprite.property("FasciaEdge")?;
    FASCIA_EDGES.iter().copied().find(|e| *e == edge)
}

/// G5.
pub fn should_have_collision(sprite: &Sprite) -> bool {
    COLLISION_FLAGS.iter().any(|f| sprite.has_flag(f))
}

/// G4: an integer property within a range, else 0.
fn bounded_integer(sprite: &Sprite, key: &str, range: std::ops::RangeInclusive<i32>) -> i32 {
    sprite
        .property(key)
        .and_then(|v| v.parse::<i32>().ok())
        .filter(|v| range.contains(v))
        .unwrap_or(0)
}

/// G4: `getSurface`.
pub fn surface(sprite: &Sprite) -> i32 {
    bounded_integer(sprite, "Surface", SURFACE_RANGE)
}

/// G4: `getItemHeight`.
pub fn item_height(sprite: &Sprite) -> i32 {
    bounded_integer(sprite, "ItemHeight", SURFACE_RANGE)
}

/// G4: `getStackReplaceTileOffset`.
pub fn stack_replace_tile_offset(sprite: &Sprite) -> i32 {
    sprite
        .property("StackReplaceTileOffset")
        .and_then(|v| v.parse().ok())
        .unwrap_or(0)
}

/// G4: `getSlopedSurfaceDirection`.
pub fn sloped_surface_direction(sprite: &Sprite) -> Option<&'static str> {
    let value = sprite.property("SlopedSurfaceDirection")?.trim();
    DIRECTIONS
        .iter()
        .copied()
        .find(|d| d.eq_ignore_ascii_case(value))
}

/// G4: `getSlopedSurfaceHeightMin` and `...Max` of the property container.
pub fn sloped_surface_height(sprite: &Sprite, key: &str) -> i32 {
    sprite
        .property(key)
        .and_then(|v| v.parse::<i32>().ok())
        .map_or(0, |v| {
            v.clamp(*SLOPED_HEIGHT_RANGE.start(), *SLOPED_HEIGHT_RANGE.end())
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sheet_ids_come_from_the_last_name_part() {
        assert_eq!(sheet_grid_id("walls_01_12"), Ok(12));
        assert_eq!(sheet_grid_id(""), Ok(-1));
        assert_eq!(sheet_grid_id("media/ui/missing-tile.png"), Ok(-1));
        assert!(sheet_grid_id("a_b").is_err());
    }
}
