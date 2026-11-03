//! Rooms and buildings of the meta grid: cell-based ids, bounds and levels (spec map-files.md R1 to R3, H4, H6).

use super::grid::CellPos;
use super::header::{MetaObject, SquareRect};

/// H6: the room name that marks an outside area of a building (any letter case).
const EMPTY_OUTSIDE_NAME: &str = "emptyoutside";
/// R3: the levels a building without rooms reports.
const NO_ROOMS_MIN_LEVEL: i32 = 100;
const NO_ROOMS_MAX_LEVEL: i32 = -100;
/// R1, R2: the cell part of an id is `cy * 65536 + cx`, shifted above the 32-bit position.
const CELL_Y_FACTOR: i64 = 65_536;
const POSITION_BITS: u32 = 32;

/// R1, R2: the id of the room or building at position `n` of a cell's list: `((cy * 65536 + cx) * 2^32) + n`.
pub fn cell_based_id(cell: CellPos, n: usize) -> i64 {
    let cell_part = i64::from(cell.1) * CELL_Y_FACTOR + i64::from(cell.0);
    cell_part
        .wrapping_mul(1 << POSITION_BITS)
        .wrapping_add(n as i64)
}

/// H6.
pub fn is_empty_outside_name(name: &str) -> bool {
    name.eq_ignore_ascii_case(EMPTY_OUTSIDE_NAME)
}

/// R3: the lowest corner and the highest x + width and y + height over some rectangles. Without rectangles the
/// corner is the largest number and the far corner the smallest, so no square or chunk lies inside.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bounds {
    pub x: i32,
    pub y: i32,
    pub x2: i32,
    pub y2: i32,
}

impl Bounds {
    pub const NOTHING: Bounds = Bounds {
        x: i32::MAX,
        y: i32::MAX,
        x2: i32::MIN,
        y2: i32::MIN,
    };

    pub fn including(self, rect: &SquareRect) -> Bounds {
        Bounds {
            x: self.x.min(rect.x),
            y: self.y.min(rect.y),
            x2: self.x2.max(rect.x2()),
            y2: self.y2.max(rect.y2()),
        }
    }

    pub fn of_rects<'a>(rects: impl IntoIterator<Item = &'a SquareRect>) -> Bounds {
        rects.into_iter().fold(Bounds::NOTHING, Bounds::including)
    }
}

/// A room or an outside area of a cell header.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Room {
    /// R1.
    pub id: i64,
    pub cell: CellPos,
    pub name: String,
    pub level: i32,
    pub rects: Vec<SquareRect>,
    /// H4: world squares (Lua reads them relative to the room's lowest corner: [`Room::meta_object_offsets`]).
    pub meta_objects: Vec<MetaObject>,
    pub bounds: Bounds,
    /// R3: the sum of rectangle areas, overlaps counted twice.
    pub area: i64,
    pub empty_outside: bool,
}

impl Room {
    /// R4: a rectangle of the room holds the square.
    pub fn holds(&self, x: i32, y: i32) -> bool {
        self.rects.iter().any(|r| r.holds(x, y))
    }

    /// H4: each meta object's type and position relative to the room's lowest corner.
    pub fn meta_object_offsets(&self) -> Vec<(i32, i32, i32)> {
        self.meta_objects
            .iter()
            .map(|o| {
                (
                    o.kind,
                    o.x.wrapping_sub(self.bounds.x),
                    o.y.wrapping_sub(self.bounds.y),
                )
            })
            .collect()
    }
}

/// A building of a cell header, with its rooms (indices into the meta grid's rooms).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Building {
    /// R2.
    pub id: i64,
    pub cell: CellPos,
    /// The folder (priority position) whose header holds it.
    pub folder: usize,
    /// R2: its rooms and its outside areas, each in record order.
    pub rooms: Vec<usize>,
    pub empty_outside: Vec<usize>,
    /// R3: over all rectangles of its rooms and outside areas.
    pub bounds: Bounds,
    pub min_level: i32,
    pub max_level: i32,
    /// R3: its first room is below level 0.
    pub basement: bool,
}

/// R2, R3: a building from a header record's room numbers (indices into `rooms`, which holds this header's
/// rooms from `first_room` on). Room numbers outside the header's list are skipped.
pub fn make_building(
    rooms: &[Room],
    header_rooms: std::ops::Range<usize>,
    members: &[i32],
    (id, cell, folder): (i64, CellPos, usize),
) -> Building {
    let mut building = Building {
        id,
        cell,
        folder,
        rooms: Vec::new(),
        empty_outside: Vec::new(),
        bounds: Bounds::NOTHING,
        min_level: NO_ROOMS_MIN_LEVEL,
        max_level: NO_ROOMS_MAX_LEVEL,
        basement: false,
    };
    for &number in members {
        let Some(index) = usize::try_from(number)
            .ok()
            .map(|n| header_rooms.start + n)
            .filter(|i| header_rooms.contains(i))
        else {
            continue;
        };
        let room = &rooms[index];
        building.bounds = room.rects.iter().fold(building.bounds, Bounds::including);
        if room.empty_outside {
            building.empty_outside.push(index);
        } else {
            building.rooms.push(index);
            building.min_level = building.min_level.min(room.level);
            building.max_level = building.max_level.max(room.level);
        }
    }
    building.basement = building.rooms.first().is_some_and(|&r| rooms[r].level < 0);
    building
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_put_the_cell_above_the_position() {
        assert_eq!(cell_based_id((4, 28), 0), 7_881_316_527_767_552);
        assert_eq!(cell_based_id((4, 28), 2), 7_881_316_527_767_554);
    }

    fn room(name: &str, level: i32, rect: SquareRect) -> Room {
        Room {
            id: 0,
            cell: (0, 0),
            name: name.to_owned(),
            level,
            rects: vec![rect],
            meta_objects: vec![MetaObject {
                kind: 3,
                x: rect.x + 1,
                y: rect.y + 2,
            }],
            bounds: Bounds::of_rects([&rect]),
            area: rect.area(),
            empty_outside: is_empty_outside_name(name),
        }
    }

    #[test]
    fn a_building_splits_rooms_from_outside_areas_and_takes_their_bounds() {
        let rect = |x, y, w, h| SquareRect {
            x,
            y,
            width: w,
            height: h,
        };
        let rooms = vec![
            room("other cell", 0, rect(0, 0, 1, 1)),
            room("EmptyOutside", 0, rect(10, 10, 5, 2)),
            room("cellar", -1, rect(12, 8, 2, 2)),
            room("attic", 2, rect(11, 11, 1, 1)),
        ];
        let b = make_building(&rooms, 1..4, &[0, 1, 2, 7, -1], (9, (0, 0), 0));
        assert_eq!(b.empty_outside, [1]);
        assert_eq!(b.rooms, [2, 3]);
        assert_eq!(
            b.bounds,
            Bounds {
                x: 10,
                y: 8,
                x2: 15,
                y2: 12
            }
        );
        assert_eq!((b.min_level, b.max_level, b.basement), (-1, 2, true));
        assert_eq!(rooms[2].meta_object_offsets(), [(3, 1, 2)]);
        let empty = make_building(&rooms, 1..4, &[], (9, (0, 0), 0));
        assert_eq!((empty.min_level, empty.max_level), (100, -100));
        assert_eq!(empty.bounds, Bounds::NOTHING);
    }
}
