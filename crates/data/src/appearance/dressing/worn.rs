//! The clothing a character wears, in the order it is worn, and how a new garment finds its place.
//! spec: data.clothing.outfits.001 O6, O8.

use super::colour::Tint;
use super::locations::BodyLocations;

/// One worn garment as the character keeps it (O8).
#[derive(Debug, Clone, PartialEq)]
pub struct WornItem {
    /// The item script's full type.
    pub item_type: String,
    /// The slot it is worn in, and the slot's position in the group order.
    pub location: String,
    pub location_index: usize,
    /// The clothing item file's name.
    pub clothing_item_name: String,
    pub hue: f32,
    pub tint: Tint,
    /// Which base texture and texture choice were picked (-1 for none, O5).
    pub base_texture: i32,
    pub texture_choice: i32,
    pub decal: Option<String>,
}

/// O6: the garments worn, in order.
#[derive(Debug, Clone, Default)]
pub struct WornItems {
    pub items: Vec<WornItem>,
}

impl WornItems {
    /// O6 steps 1 to 3: removes what the new garment replaces (the same slot unless it holds several items, and
    /// every slot that excludes its slot), then inserts it before the first garment whose slot comes later in
    /// the group order, else at the end.
    pub fn put_on(&mut self, item: WornItem, locations: &BodyLocations) {
        let slot = item.location_index;
        let keeps_neighbours = locations.holds_several_items(slot);
        self.items.retain(|worn| {
            let same_slot = worn.location_index == slot;
            let excluded = locations.exclude_each_other(worn.location_index, slot);
            !((same_slot && !keeps_neighbours) || excluded)
        });
        let place = self
            .items
            .iter()
            .position(|worn| worn.location_index > slot)
            .unwrap_or(self.items.len());
        self.items.insert(place, item);
    }

    /// The full types in order.
    pub fn types(&self) -> Vec<&str> {
        self.items
            .iter()
            .map(|item| item.item_type.as_str())
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn locations() -> BodyLocations {
        let mut locations = BodyLocations::default();
        for (id, multi) in [
            ("belt", false),
            ("hat", false),
            ("mask", false),
            ("shirt", false),
            ("pants", false),
            ("skirt", false),
            ("bandage", true),
        ] {
            locations.add_location(id, multi);
        }
        locations.set_exclusive("pants", "skirt");
        locations.set_exclusive("hat", "mask");
        locations
    }

    fn item(name: &str, id: &str, locations: &BodyLocations) -> WornItem {
        WornItem {
            item_type: name.to_owned(),
            location: id.to_owned(),
            location_index: locations.index_of(id).unwrap(),
            clothing_item_name: name.to_owned(),
            hue: 0.0,
            tint: Tint::WHITE,
            base_texture: 0,
            texture_choice: -1,
            decal: None,
        }
    }

    fn worn_after(puts: &[(&str, &str)]) -> Vec<String> {
        let locations = locations();
        let mut worn = WornItems::default();
        for (name, id) in puts {
            worn.put_on(item(name, id, &locations), &locations);
        }
        worn.types().iter().map(|t| (*t).to_owned()).collect()
    }

    #[test]
    fn garments_are_ordered_by_slot_wherever_they_were_added() {
        assert_eq!(
            worn_after(&[
                ("shirt", "shirt"),
                ("belt", "belt"),
                ("pants", "pants"),
                ("hat", "hat")
            ]),
            ["belt", "hat", "shirt", "pants"]
        );
    }

    #[test]
    fn a_second_garment_in_a_slot_replaces_the_first_unless_the_slot_holds_several() {
        assert_eq!(worn_after(&[("hat1", "hat"), ("hat2", "hat")]), ["hat2"]);
        assert_eq!(
            worn_after(&[("b1", "bandage"), ("b2", "bandage")]),
            ["b1", "b2"]
        );
    }

    #[test]
    fn exclusive_slots_remove_each_other_in_both_directions() {
        assert_eq!(
            worn_after(&[("pants", "pants"), ("skirt", "skirt")]),
            ["skirt"]
        );
        assert_eq!(
            worn_after(&[("skirt", "skirt"), ("pants", "pants")]),
            ["pants"]
        );
        assert_eq!(
            worn_after(&[("hat", "hat"), ("mask", "mask"), ("shirt", "shirt")]),
            ["mask", "shirt"]
        );
    }
}
