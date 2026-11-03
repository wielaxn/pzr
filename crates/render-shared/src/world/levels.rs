//! Which levels are drawn (spec render.visibility.levels.001, render.visibility.building.001;
//! `spec/render/visibility.md` L1, B1, B3).
//!
//! A player on level z sees levels 0 to z. Levels above are drawn only as part of a building that is not
//! collapsed. A building collapses when the player's square is in one of its rooms; it then draws nothing above
//! the player's level. A doorway square has no room, so it counts as outside and collapses nothing.

use super::WorldSource;

/// What is drawn above the player's level.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LevelPlan {
    pub player_level: i32,
    /// B1: the building (index in the grid's buildings) the player is inside, which draws nothing above the
    /// player's level.
    pub collapsed_building: Option<usize>,
}

/// The plan for a player on a square.
pub fn plan_levels(world: &WorldSource, x: i32, y: i32, level: i32) -> LevelPlan {
    LevelPlan {
        player_level: level,
        collapsed_building: building_of_room_at(world, x, y, level),
    }
}

impl LevelPlan {
    /// Whether the square at (x, y) on `level` is drawn.
    pub fn draws(&self, world: &WorldSource, x: i32, y: i32, level: i32) -> bool {
        if level <= self.player_level {
            return true;
        }
        match self.collapsed_building {
            Some(building) => !building_covers(world, building, x, y),
            None => true,
        }
    }
}

/// The building whose room holds the square on that level.
fn building_of_room_at(world: &WorldSource, x: i32, y: i32, level: i32) -> Option<usize> {
    let grid = world.grid();
    let room = grid.room_at(x, y, level)?;
    grid.buildings.iter().position(|building| {
        building
            .rooms
            .iter()
            .any(|&index| grid.rooms[index].id == room.id)
    })
}

/// Whether any room of the building, on any level, has a rectangle over the square's column.
fn building_covers(world: &WorldSource, building: usize, x: i32, y: i32) -> bool {
    let grid = world.grid();
    grid.buildings[building]
        .rooms
        .iter()
        .any(|&index| grid.rooms[index].holds(x, y))
}
