//! The rules run over the sprites of one tileset pass after its tiles are read: open doors, moveable groups and
//! sprite grids (spec tile-definitions.md D1 to D3, M1 to M9).

use std::collections::HashMap;

use super::names::object_type;
use super::registry::ValueRegistry;
use super::sprite::{GridPlace, Sprite};

/// D1: the open-door thresholds and the step to the open sprite of an ordinary door.
const DOUBLE_DOOR_OPEN_FROM: i32 = 5;
const GARAGE_DOOR_OPEN_FROM: i32 = 4;
const OPEN_SPRITE_STEP: usize = 2;
/// D1: a value that is not an integer counts as this.
const NOT_AN_INTEGER: i32 = -1;
/// M2 to M8: the facings in their fixed order.
const FACINGS: [&str; 4] = ["N", "E", "S", "W"];
const NO_GRID: &str = "None";
/// M4: most members of a moveable group that is not a grid.
const MOST_GROUP_MEMBERS: usize = 4;

pub type SpriteMap = HashMap<String, Sprite>;

fn integer(text: Option<&str>) -> i32 {
    text.and_then(|t| t.parse().ok()).unwrap_or(NOT_AN_INTEGER)
}

/// Runs D1, then M1 to M9, over the pass's sprites (names in tile order).
pub fn run_tileset_rules(sprites: &mut SpriteMap, pass: &[String], registry: &ValueRegistry) {
    open_doors(sprites, pass);
    for name in pass {
        mark_car_stoppers(sprites, name);
    }
    for group in moveable_groups(sprites, pass) {
        apply_group(sprites, pass, registry, &group);
    }
}

/// D1, D2.
fn open_doors(sprites: &mut SpriteMap, pass: &[String]) {
    let door_types = [object_type("doorN"), object_type("doorW")];
    for (position, name) in pass.iter().enumerate() {
        let Some(door) = sprites.get(name) else {
            continue;
        };
        let Some(kind) = door.object_type.filter(|t| door_types.contains(t)) else {
            continue;
        };
        if door.has_flag("open") {
            continue;
        }
        let opens_itself = if let Some(v) = door.property("DoubleDoor") {
            Some(integer(Some(v)) >= DOUBLE_DOOR_OPEN_FROM)
        } else {
            door.property("GarageDoor")
                .map(|v| integer(Some(v)) >= GARAGE_DOOR_OPEN_FROM)
        };
        match opens_itself {
            Some(true) => sprites
                .entry(name.clone())
                .and_modify(|s| s.set_flag("open")),
            Some(false) => continue,
            None => {
                let Some(target) = pass.get(position + OPEN_SPRITE_STEP) else {
                    continue;
                };
                let door_flag = if kind == object_type("doorN") {
                    "doorN"
                } else {
                    "doorW"
                };
                sprites.entry(target.clone()).and_modify(|s| {
                    s.object_type = Some(kind);
                    s.set_flag(door_flag);
                    s.set_flag("open");
                })
            }
        };
    }
}

/// M1.
fn mark_car_stoppers(sprites: &mut SpriteMap, name: &str) {
    if let Some(sprite) = sprites.get_mut(name)
        && sprite.property("StopCar").is_some()
        && sprite.object_type != Some(object_type("tree"))
    {
        sprite.object_type = Some(object_type("isMoveAbleObject"));
    }
}

/// M2: groups of `<GroupName> <CustomName>` in first-member order, members as pass positions in tile order.
fn moveable_groups(sprites: &SpriteMap, pass: &[String]) -> Vec<Vec<usize>> {
    let mut keys: Vec<String> = Vec::new();
    let mut groups: Vec<Vec<usize>> = Vec::new();
    for (position, name) in pass.iter().enumerate() {
        let Some(key) = sprites.get(name).and_then(group_key) else {
            continue;
        };
        match keys.iter().position(|k| *k == key) {
            Some(i) => groups[i].push(position),
            None => {
                keys.push(key);
                groups.push(vec![position]);
            }
        }
    }
    groups
}

fn group_key(sprite: &Sprite) -> Option<String> {
    let custom = sprite.property("CustomName")?;
    let group = sprite.property("GroupName")?;
    let joins = if sprite.property("IsMoveAble").is_some() {
        !custom.is_empty()
    } else {
        sprite.property("SpriteGridPos").is_some() && !custom.trim().is_empty()
    };
    joins.then(|| format!("{group} {custom}"))
}

fn is_grid_member(sprite: &Sprite) -> bool {
    sprite
        .property("SpriteGridPos")
        .is_some_and(|p| p != NO_GRID)
}

fn facing_of(sprite: &Sprite) -> Option<usize> {
    let facing = sprite.property("Facing")?;
    FACINGS.iter().position(|f| *f == facing)
}

/// M3 to M9.
fn apply_group(
    sprites: &mut SpriteMap,
    pass: &[String],
    registry: &ValueRegistry,
    group: &[usize],
) {
    let members: Vec<&Sprite> = group
        .iter()
        .filter_map(|&p| sprites.get(&pass[p]))
        .collect();
    let Some(first) = members.first() else { return };
    let grid = is_grid_member(first);
    let valid = members
        .iter()
        .all(|m| is_grid_member(m) == grid && facing_of(m).is_some());
    if !valid {
        return;
    }
    let facings: Vec<usize> = members.iter().filter_map(|m| facing_of(m)).collect();
    if grid {
        apply_sprite_grid(sprites, pass, registry, group, &facings);
    } else {
        let duplicate = (1..facings.len()).any(|i| facings[..i].contains(&facings[i]));
        if group.len() <= MOST_GROUP_MEMBERS && !duplicate {
            apply_offsets(sprites, pass, registry, group, &facings);
        }
    }
}

/// M5: each member gets the position difference to the member of every other facing.
fn apply_offsets(
    sprites: &mut SpriteMap,
    pass: &[String],
    registry: &ValueRegistry,
    group: &[usize],
    facings: &[usize],
) {
    for (i, &own) in group.iter().enumerate() {
        for (j, &other) in group.iter().enumerate() {
            if i == j {
                continue;
            }
            let offset = other as i64 - own as i64;
            let key = format!("{}offset", FACINGS[facings[j]]);
            if let Some(sprite) = sprites.get_mut(&pass[own]) {
                sprite.set(registry, &key, &offset.to_string());
            }
        }
    }
}

/// One member's cell in its facing's grid (M6).
struct Cell {
    position: usize,
    x: i32,
    y: i32,
    z: i32,
}

/// M6 to M8.
fn apply_sprite_grid(
    sprites: &mut SpriteMap,
    pass: &[String],
    registry: &ValueRegistry,
    group: &[usize],
    facings: &[usize],
) {
    let mut by_facing: Vec<Vec<Cell>> = (0..FACINGS.len()).map(|_| Vec::new()).collect();
    for (&position, &facing) in group.iter().zip(facings) {
        let Some(cell) = sprites
            .get(&pass[position])
            .and_then(|s| grid_cell(s, position))
        else {
            return;
        };
        by_facing[facing].push(cell);
    }
    let sizes: Vec<usize> = by_facing.iter().map(Vec::len).filter(|n| *n > 0).collect();
    if sizes.is_empty() || sizes.iter().any(|n| *n != sizes[0]) {
        return;
    }
    let mut grids: Vec<Option<(Vec<GridPlace>, usize)>> = Vec::new();
    for cells in &by_facing {
        if cells.is_empty() {
            grids.push(None);
            continue;
        }
        let Some(grid) = build_grid(cells, pass) else {
            return;
        };
        grids.push(Some(grid));
    }
    for (facing, cells) in by_facing.iter().enumerate() {
        let Some((places, _)) = &grids[facing] else {
            continue;
        };
        for (cell, place) in cells.iter().zip(places) {
            let Some(sprite) = sprites.get_mut(&pass[cell.position]) else {
                continue;
            };
            sprite.grid = Some(place.clone());
            for (other, grid) in grids.iter().enumerate() {
                if let (true, Some((_, anchor))) = (other != facing, grid) {
                    let offset = *anchor as i64 - cell.position as i64;
                    sprite.set(
                        registry,
                        &format!("{}offset", FACINGS[other]),
                        &offset.to_string(),
                    );
                }
            }
        }
    }
}

/// M6: `x,y` or `x,y,z`, the level replaced by `SpriteGridLevel`; `None` makes the group change nothing.
fn grid_cell(sprite: &Sprite, position: usize) -> Option<Cell> {
    let parts: Vec<i32> = sprite
        .property("SpriteGridPos")?
        .split(',')
        .map(|p| p.trim().parse().ok())
        .collect::<Option<_>>()?;
    let (x, y, z) = match parts[..] {
        [x, y] => (x, y, 0),
        [x, y, z] => (x, y, z),
        _ => return None,
    };
    let z = match sprite.property("SpriteGridLevel") {
        Some(level) => level.trim().parse().ok()?,
        None => z,
    };
    (x >= 0 && y >= 0 && z >= 0).then_some(Cell { position, x, y, z })
}

/// M6, M7: the places of one facing's members, in member order, and the anchor's pass position.
fn build_grid(cells: &[Cell], pass: &[String]) -> Option<(Vec<GridPlace>, usize)> {
    let width = cells.iter().map(|c| c.x).max()? + 1;
    let height = cells.iter().map(|c| c.y).max()? + 1;
    let levels = cells.iter().map(|c| c.z).max()? + 1;
    for (i, a) in cells.iter().enumerate() {
        if cells[..i]
            .iter()
            .any(|b| (b.x, b.y, b.z) == (a.x, a.y, a.z))
        {
            return None;
        }
    }
    if (0..levels).any(|level| cells.iter().all(|c| c.z != level)) {
        return None;
    }
    let index = |c: &Cell| c.x + c.y * width + c.z * width * height;
    let anchor = cells.iter().filter(|c| c.z == 0).min_by_key(|c| index(c))?;
    let anchor_name = pass[anchor.position].clone();
    let places = cells
        .iter()
        .map(|c| GridPlace {
            width,
            height,
            levels,
            x: c.x,
            y: c.y,
            z: c.z,
            index: index(c),
            count: width * height * levels,
            anchor: anchor_name.clone(),
        })
        .collect();
    Some((places, anchor.position))
}
