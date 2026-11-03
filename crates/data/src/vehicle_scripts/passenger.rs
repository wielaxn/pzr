//! A seat or other place a character takes in a vehicle (spec vehicles.md P1 to P4).

use crate::items::read_boolean;
use crate::script::Block;

use super::part_blocks::PartAnim;
use super::values::{block_id, find_or_add, nested_entries, number, text_or_none, vector};

const DEFAULT_SWITCH_RATE: f32 = 1.0;

/// Where a character stands or sits relative to the vehicle (P2).
#[derive(Debug, Clone, PartialEq)]
pub struct Position {
    pub id: Option<String>,
    pub rotate: [f32; 3],
    pub offset: [f32; 3],
    pub area: Option<String>,
}

/// How a character changes seats (P3). No Lua view.
#[derive(Debug, Clone, PartialEq)]
pub struct SwitchSeat {
    pub id: Option<String>,
    pub anim: Option<String>,
    pub rate: f32,
    pub sound: Option<String>,
}

/// One passenger place of a vehicle script (P1).
#[derive(Debug, Clone, PartialEq)]
pub struct Passenger {
    pub id: Option<String>,
    pub area: Option<String>,
    pub door: Option<String>,
    pub door2: Option<String>,
    pub has_roof: bool,
    pub show_passenger: bool,
    pub anims: Vec<PartAnim>,
    pub positions: Vec<Position>,
    pub switch_seats: Vec<SwitchSeat>,
}

impl Passenger {
    /// P1: a passenger with the defaults of one that sets nothing.
    pub fn new(id: Option<&str>) -> Passenger {
        Passenger {
            id: id.map(str::to_owned),
            area: None,
            door: None,
            door2: None,
            has_roof: true,
            show_passenger: false,
            anims: Vec::new(),
            positions: Vec::new(),
            switch_seats: Vec::new(),
        }
    }

    /// P1: applies one `passenger` block.
    pub fn apply_block(&mut self, block: &Block<'_>) -> Result<(), String> {
        for (key, value) in nested_entries(block) {
            match key {
                "area" => self.area = text_or_none(value),
                "door" => self.door = text_or_none(value),
                "door2" => self.door2 = text_or_none(value),
                "hasRoof" => self.has_roof = read_boolean(value),
                "showPassenger" => self.show_passenger = read_boolean(value),
                _ => {}
            }
        }
        for child in block.children() {
            match child.kind() {
                "anim" => PartAnim::merge(&mut self.anims, child)?,
                "position" => self.apply_position(child)?,
                "switchSeat" => self.apply_switch_seat(child)?,
                _ => {}
            }
        }
        Ok(())
    }

    /// P2: a `position` block with no entries at all removes the position with its id and creates nothing;
    /// otherwise it updates or adds the position.
    fn apply_position(&mut self, block: &Block<'_>) -> Result<(), String> {
        let id = block_id(block);
        if block.entries().next().is_none() {
            self.positions.retain(|p| p.id.as_deref() != id);
            return Ok(());
        }
        let position = find_or_add(
            &mut self.positions,
            id,
            |p| p.id.as_deref(),
            || Position {
                id: id.map(str::to_owned),
                rotate: [0.0; 3],
                offset: [0.0; 3],
                area: None,
            },
        );
        for (key, value) in nested_entries(block) {
            match key {
                "rotate" => position.rotate = vector(key, value)?,
                "offset" => position.offset = vector(key, value)?,
                "area" => position.area = text_or_none(value),
                _ => {}
            }
        }
        Ok(())
    }

    /// P3: the same removal and update rules as a position.
    fn apply_switch_seat(&mut self, block: &Block<'_>) -> Result<(), String> {
        let id = block_id(block);
        if block.entries().next().is_none() {
            self.switch_seats.retain(|s| s.id.as_deref() != id);
            return Ok(());
        }
        let seat = find_or_add(
            &mut self.switch_seats,
            id,
            |s| s.id.as_deref(),
            || SwitchSeat {
                id: id.map(str::to_owned),
                anim: None,
                rate: DEFAULT_SWITCH_RATE,
                sound: None,
            },
        );
        for (key, value) in nested_entries(block) {
            match key {
                "anim" => seat.anim = text_or_none(value),
                "rate" => seat.rate = number(key, value)?,
                "sound" => seat.sound = text_or_none(value),
                _ => {}
            }
        }
        Ok(())
    }

    /// P4: a copy from a template keeps everything but the area of each position.
    pub fn copy_from_template(&self) -> Passenger {
        let mut copy = self.clone();
        for position in &mut copy.positions {
            position.area = None;
        }
        copy
    }

    /// V9a: the positions' offsets scaled by the model scale.
    pub fn scale_by(&mut self, scale: f32) {
        for position in &mut self.positions {
            position.offset = position.offset.map(|v| v * scale);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::script::read_generic_block;

    fn passenger(texts: &[&str]) -> Passenger {
        let mut passenger = Passenger::new(Some("Seat"));
        for text in texts {
            passenger
                .apply_block(&read_generic_block(text).unwrap())
                .unwrap();
        }
        passenger
    }

    #[test]
    fn an_empty_position_block_removes_the_position_and_creates_nothing() {
        let p = passenger(&[
            "passenger Seat { position inside { offset = 1 2 3, } position outside { area = A, } }",
            "passenger Seat { position inside { } position nowhere { } }",
        ]);
        assert_eq!(p.positions.len(), 1);
        assert_eq!(p.positions[0].id.as_deref(), Some("outside"));
    }

    #[test]
    fn a_second_position_block_updates_by_id() {
        let p = passenger(&[
            "passenger Seat { position inside { offset = 1 2 3, } }",
            "passenger Seat { position inside { rotate = 4 5 6, } }",
        ]);
        assert_eq!(p.positions.len(), 1);
        assert_eq!(
            (p.positions[0].offset, p.positions[0].rotate),
            ([1.0, 2.0, 3.0], [4.0, 5.0, 6.0])
        );
    }

    #[test]
    fn copying_from_a_template_drops_the_position_areas_only() {
        let p = passenger(&[
            "passenger Seat { door = D, position outside { area = A, offset = 1 1 1, } }",
        ]);
        let copy = p.copy_from_template();
        assert_eq!(copy.positions[0].area, None);
        assert_eq!(copy.positions[0].offset, [1.0, 1.0, 1.0]);
        assert_eq!(copy.door.as_deref(), Some("D"));
        assert_eq!(p.positions[0].area.as_deref(), Some("A"));
    }

    #[test]
    fn defaults_and_bad_numbers() {
        let p = passenger(&["passenger Seat { }"]);
        assert!(p.has_roof && !p.show_passenger);
        let mut p = Passenger::new(Some("Seat"));
        let bad = read_generic_block("passenger Seat { position a { offset = 1 2, } }").unwrap();
        assert!(p.apply_block(&bad).is_err());
    }
}
