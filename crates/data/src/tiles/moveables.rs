//! The weight a moveable item takes from its world sprite when an instance of it is made (spec
//! item-derived-properties.md D22; tile-definitions.md "Moveable items").

use crate::items::{ItemScript, KeyValue, find_item_key, read_number};

use super::load::SpriteTable;

const MOVEABLE_TYPE: &str = "base:moveable";
const SPRITE_KEY: &str = "worldobjectsprite";
/// D22: the sprite's pick-up weight is in tenths.
const PICK_UP_WEIGHT_PER_UNIT: f32 = 10.0;
/// D22: the weight without a usable sprite, and of a moveable item with no display name of its own.
const WEIGHT_WITHOUT_SPRITE: f32 = 1.0;
const WEIGHT_WITHOUT_OWN_NAME: f32 = 0.0;

/// D22: the weight a new instance of a moveable item gives its script item; `None` for other item types (they
/// keep their weight). `has_own_display_name` is false when the display name is the full type (N3).
pub fn moveable_instance_weight(
    item: &ItemScript,
    has_own_display_name: bool,
    sprites: &SpriteTable,
) -> Option<f32> {
    if item.item_type() != Some(MOVEABLE_TYPE) {
        return None;
    }
    if !has_own_display_name {
        return Some(WEIGHT_WITHOUT_OWN_NAME);
    }
    let sprite_name = match find_item_key(SPRITE_KEY).and_then(|id| item.script_value(id)) {
        Some(KeyValue::Text(name)) => name.as_str(),
        _ => return Some(WEIGHT_WITHOUT_SPRITE),
    };
    let weight = sprites
        .sprites
        .get(sprite_name)
        .filter(|s| s.property("IsMoveAble").is_some())
        .map_or(WEIGHT_WITHOUT_SPRITE, |s| {
            s.property("PickUpWeight")
                .and_then(read_number)
                .map_or(WEIGHT_WITHOUT_SPRITE, |w| w / PICK_UP_WEIGHT_PER_UNIT)
        });
    Some(weight)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::load;
    use crate::tiles::{Sprite, SpriteTable};

    fn table() -> SpriteTable {
        let mut t = SpriteTable::default();
        let mut sign = Sprite::default();
        sign.properties.insert("IsMoveAble".into(), String::new());
        sign.properties.insert("PickUpWeight".into(), "5".into());
        t.sprites.insert("sign_0".into(), sign);
        let mut plain = Sprite::default();
        plain.properties.insert("PickUpWeight".into(), "5".into());
        t.sprites.insert("plain_0".into(), plain);
        t
    }

    #[test]
    fn moveable_weight_follows_the_sprite_rules() {
        let l = load(&[(
            "a.txt",
            "module T { item A { ItemType = Moveable, WorldObjectSprite = sign_0, Weight = 7, } \
             item B { ItemType = Moveable, WorldObjectSprite = plain_0, } item C { ItemType = Moveable, WorldObjectSprite = nowhere_0, } \
             item D { ItemType = Normal, Weight = 7, } }",
        )]);
        let weight = |full: &str, own: bool| {
            moveable_instance_weight(l.items.catalog.get(full).unwrap(), own, &table())
        };
        assert_eq!(weight("T.A", true), Some(0.5));
        assert_eq!(weight("T.A", false), Some(0.0));
        assert_eq!(weight("T.B", true), Some(1.0));
        assert_eq!(weight("T.C", true), Some(1.0));
        assert_eq!(weight("T.D", true), None);
    }
}
