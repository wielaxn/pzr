//! The nested blocks of a vehicle script and how each joins the lists of the script (spec vehicles.md G1, M1,
//! A1, A2, W1, P1, T1, T2, Y1, K1, L1, S1).

use crate::script::Block;

use super::geometry::{Area, Attachment, MAX_PHYSICS_SHAPES, PhysicsShape, Wheel, merge_model};
use super::glob::wildcard_matches;
use super::part::VehiclePart;
use super::passenger::Passenger;
use super::script::VehicleScript;
use super::values::{block_id, nested_entries, number, text_or_none};

/// L1: the id of the part a lightbar block adds.
const LIGHTBAR_PART_ID: &str = "lightbar";
/// L1: a light colour is three numbers separated by `;`.
const COLOUR_SEPARATOR: char = ';';
const COLOUR_PARTS: usize = 3;
const WILDCARD: char = '*';

impl VehicleScript {
    /// Applies one nested block by its kind (case-sensitive); other kinds are ignored. The `sound` block has no
    /// Lua view and nothing in it can fail, so it is not kept.
    pub(super) fn apply_block(&mut self, block: &Block<'_>) -> Result<(), String> {
        match block.kind() {
            "model" => merge_model(&mut self.models, block),
            "area" => Area::merge(&mut self.areas, block),
            "attachment" => Attachment::merge(&mut self.attachments, block),
            "wheel" => Wheel::merge(&mut self.wheels, None, block),
            "crawlThroughWheel" => Wheel::merge(
                &mut self.wheels,
                Some(&mut self.crawl_through_wheels),
                block,
            ),
            "passenger" => self.apply_passenger(block),
            "part" => self.apply_part(block),
            "physics" => self.apply_physics_shape(block),
            "skin" => {
                self.apply_skin(block);
                Ok(())
            }
            "lightbar" => self.apply_lightbar(block),
            _ => Ok(()),
        }
    }

    /// T1, T2: a part block updates the part with its id, adds one, or with a `*` in the id updates every part
    /// there so far that matches and adds nothing.
    fn apply_part(&mut self, block: &Block<'_>) -> Result<(), String> {
        let id = block_id(block);
        if let Some(pattern) = id.filter(|id| id.contains(WILDCARD)) {
            for part in &mut self.parts {
                if part
                    .id
                    .as_deref()
                    .is_some_and(|id| wildcard_matches(pattern, id))
                {
                    part.apply_block(block)?;
                }
            }
            return Ok(());
        }
        let existing =
            id.and_then(|id| self.parts.iter().position(|p| p.id.as_deref() == Some(id)));
        let at = existing.unwrap_or_else(|| {
            self.parts.push(VehiclePart::new(id));
            self.parts.len() - 1
        });
        self.parts[at].apply_block(block)
    }

    /// P1, T2: the same update, add and wildcard rules for passengers.
    fn apply_passenger(&mut self, block: &Block<'_>) -> Result<(), String> {
        let id = block_id(block);
        if let Some(pattern) = id.filter(|id| id.contains(WILDCARD)) {
            for passenger in &mut self.passengers {
                if passenger
                    .id
                    .as_deref()
                    .is_some_and(|id| wildcard_matches(pattern, id))
                {
                    passenger.apply_block(block)?;
                }
            }
            return Ok(());
        }
        let existing = id.and_then(|id| {
            self.passengers
                .iter()
                .position(|p| p.id.as_deref() == Some(id))
        });
        let at = existing.unwrap_or_else(|| {
            self.passengers.push(Passenger::new(id));
            self.passengers.len() - 1
        });
        self.passengers[at].apply_block(block)
    }

    /// Y1: a valid shape is kept while fewer than ten are kept.
    fn apply_physics_shape(&mut self, block: &Block<'_>) -> Result<(), String> {
        if let Some(shape) = PhysicsShape::read(block)?
            && self.physics_shapes.len() < MAX_PHYSICS_SHAPES
        {
            self.physics_shapes.push(shape);
        }
        Ok(())
    }

    /// K1: a skin with a missing or blank texture is dropped.
    fn apply_skin(&mut self, block: &Block<'_>) {
        let texture = nested_entries(block)
            .filter(|(key, _)| *key == "texture")
            .last()
            .and_then(|(_, value)| text_or_none(value));
        self.skins.extend(texture);
    }

    /// L1: a lightbar block with at least one entry adds a part `lightbar` unless there is one (`getHasSiren`
    /// stays as the `hasSiren` key left it). Its two light colours must be three numbers each.
    fn apply_lightbar(&mut self, block: &Block<'_>) -> Result<(), String> {
        if block.entries().next().is_none() {
            return Ok(());
        }
        for (key, value) in nested_entries(block) {
            if key == "leftCol" || key == "rightCol" {
                read_light_colour(key, value)?;
            }
        }
        if !self
            .parts
            .iter()
            .any(|p| p.id.as_deref() == Some(LIGHTBAR_PART_ID))
        {
            self.parts.push(VehiclePart::new(Some(LIGHTBAR_PART_ID)));
        }
        Ok(())
    }
}

/// L1: three numbers separated by `;`; fewer than three, or one that is not a number, is an error.
fn read_light_colour(key: &str, value: &str) -> Result<[f32; COLOUR_PARTS], String> {
    let mut colour = [0.0; COLOUR_PARTS];
    let mut pieces = value.split(COLOUR_SEPARATOR);
    for slot in &mut colour {
        let piece = pieces
            .next()
            .ok_or_else(|| format!("{key} = {value} has fewer than three numbers"))?;
        *slot = number(key, crate::script::trim_script(piece))?;
    }
    Ok(colour)
}
