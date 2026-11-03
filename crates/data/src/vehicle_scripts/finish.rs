//! The second loading step of a vehicle, after every definition is read (spec vehicles.md R3, V9, V12).

use super::crawl::crawl_offsets;
use super::script::VehicleScript;

/// V12: an item name with a `.` is a full name and is kept as written.
const MODULE_SEPARATOR: char = '.';
/// V12: what a key ring item that no item has becomes, before the item name.
const UNKNOWN_ITEM_MODULE: &str = "???";

impl VehicleScript {
    /// R3, V9: scales the numbers by the model scale, links seats to passengers, checks the wheels and works
    /// out the crawl offsets; V12: resolves the key ring items with `full_item_name`, which gives the full name
    /// of the item with a plain name (the vehicle's module first, then the others in order).
    ///
    /// The mechanic type suffix of the item types (V9c) is not stored: [`super::VehiclePart::item_types_for`]
    /// adds it when asked, which gives the same list whatever the order of the entries. The alarm fallback of
    /// V9e and the switch seat links of V9b have no Lua view and are not kept.
    pub fn finish(
        &mut self,
        full_item_name: impl Fn(&str) -> Option<String>,
    ) -> Result<(), String> {
        let scale = self.model_scale();
        self.scale_by(scale);
        self.link_container_seats();
        self.check_wheels_have_ids()?;
        self.crawl_offsets = crawl_offsets(self);
        self.resolve_key_ring_items(full_item_name);
        Ok(())
    }

    /// V9a: everything that scales, multiplied by the scale of the first model, one operation at a time.
    fn scale_by(&mut self, scale: f32) {
        let times = |values: [f32; 3]| values.map(|v| v * scale);
        self.extents = times(self.extents);
        self.max_suspension_travel_cm *= scale;
        self.suspension_rest_length *= scale;
        self.center_of_mass_offset = times(self.center_of_mass_offset);
        self.physics_chassis_shape = times(self.physics_chassis_shape);
        self.scale_shadow(scale);
        for model in &mut self.models {
            model.offset = times(model.offset);
        }
        for attachment in &mut self.attachments {
            attachment.offset = times(attachment.offset);
        }
        self.physics_shapes
            .iter_mut()
            .for_each(|s| s.scale_by(scale));
        self.wheels.iter_mut().for_each(|w| w.scale_by(scale));
        self.areas.iter_mut().for_each(|a| a.scale_by(scale));
        self.passengers.iter_mut().for_each(|p| p.scale_by(scale));
    }

    /// V9a: the shadow the script gave is scaled; otherwise it comes from the already scaled extents and mass
    /// centre.
    fn scale_shadow(&mut self, scale: f32) {
        self.shadow_extents = Some(match self.shadow_extents {
            Some([x, y]) => [x * scale, y * scale],
            None => [self.extents[0], self.extents[2]],
        });
        self.shadow_offset = Some(match self.shadow_offset {
            Some([x, y]) => [x * scale, y * scale],
            None => [self.center_of_mass_offset[0], self.center_of_mass_offset[2]],
        });
    }

    /// V9b: a container's seat id becomes the index of the passenger with that id, -1 when there is none.
    fn link_container_seats(&mut self) {
        let passenger_ids: Vec<Option<String>> =
            self.passengers.iter().map(|p| p.id.clone()).collect();
        for part in &mut self.parts {
            let Some(container) = part.container.as_mut() else {
                continue;
            };
            container.seat_index = container
                .seat
                .as_deref()
                .and_then(|seat| {
                    passenger_ids
                        .iter()
                        .position(|id| id.as_deref() == Some(seat))
                })
                .map_or(super::part_blocks::NO_SEAT, |at| at as i32);
        }
    }

    /// V9d: a wheel without an id makes the vehicle fail.
    fn check_wheels_have_ids(&self) -> Result<(), String> {
        let nameless = self
            .wheels
            .iter()
            .chain(&self.crawl_through_wheels)
            .any(|w| w.id.is_none());
        if nameless {
            return Err("a wheel has no id".to_owned());
        }
        Ok(())
    }

    /// V12: an element without a `.` becomes the full name of the item of that name, else `???.<name>`.
    fn resolve_key_ring_items(&mut self, full_item_name: impl Fn(&str) -> Option<String>) {
        let Some(items) = self.special_key_ring.as_mut() else {
            return;
        };
        for item in items {
            if item.contains(MODULE_SEPARATOR) {
                continue;
            }
            *item = full_item_name(item).unwrap_or_else(|| format!("{UNKNOWN_ITEM_MODULE}.{item}"));
        }
    }
}
