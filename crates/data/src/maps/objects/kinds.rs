//! What a sprite makes when its tile is placed on a square (spec map-files.md O4): an object of some kind, or a
//! sprite attached to another object.

use super::sprites::{SpriteKey, TileSprites};

/// The kind of object a tile makes. The names are what Lua's `getObjectName()` returns.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectKind {
    Door,
    LightSwitch,
    Curtain,
    Window,
    WindowFrame,
    Barbecue,
    Fireplace,
    CombinationWasherDryer,
    ClothingDryer,
    ClothingWasher,
    Stove,
    Jukebox,
    Radio,
    Television,
    Mannequin,
    Tree,
    Plain,
}

impl ObjectKind {
    /// `getObjectName()`.
    pub fn lua_name(self) -> &'static str {
        match self {
            ObjectKind::Door => "Door",
            ObjectKind::LightSwitch => "LightSwitch",
            ObjectKind::Curtain => "Curtain",
            ObjectKind::Window => "Window",
            ObjectKind::WindowFrame => "IsoWindowFrame",
            ObjectKind::Barbecue => "Barbecue",
            ObjectKind::Fireplace => "Fireplace",
            ObjectKind::CombinationWasherDryer => "CombinationWasherDryer",
            ObjectKind::ClothingDryer => "ClothingDryer",
            ObjectKind::ClothingWasher => "ClothingWasher",
            ObjectKind::Stove => "Stove",
            ObjectKind::Jukebox => "Jukebox",
            ObjectKind::Radio => "Radio",
            ObjectKind::Television => "Television",
            ObjectKind::Mannequin => "Mannequin",
            ObjectKind::Tree => "Tree",
            ObjectKind::Plain => "IsoObject",
        }
    }

    /// O6: kinds that enter the square's special list when placed at the end.
    pub fn is_special(self) -> bool {
        matches!(
            self,
            ObjectKind::Door | ObjectKind::Curtain | ObjectKind::Window
        )
    }
}

/// O4: what placing a sprite does, first match wins.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TileRole {
    Object(ObjectKind),
    /// O7: attached to a wall with a cut on its side, else a window frame object.
    WindowFrame,
    /// O8: attached to a countertop host, else a plain object.
    CounterTop,
    /// O10.
    WallOverlay,
    /// O11.
    FloorOverlay,
    /// O4: a `signal` value other than radio or tv adds nothing.
    Nothing,
}

/// O4: object types by name, with the kind they make: those tested first, and those tested after the containers.
const EARLY_TYPE_KINDS: [(&str, ObjectKind); 7] = [
    ("doorW", ObjectKind::Door),
    ("doorN", ObjectKind::Door),
    ("lightswitch", ObjectKind::LightSwitch),
    ("curtainN", ObjectKind::Curtain),
    ("curtainS", ObjectKind::Curtain),
    ("curtainE", ObjectKind::Curtain),
    ("curtainW", ObjectKind::Curtain),
];
const LATE_TYPE_KINDS: [(&str, ObjectKind); 2] = [
    ("jukebox", ObjectKind::Jukebox),
    ("radio", ObjectKind::Radio),
];
/// O4: container types (of a sprite with the `container` flag) and the kind they make, before the stove types.
const EARLY_CONTAINER_KINDS: [(&str, ObjectKind); 3] = [
    ("barbecue", ObjectKind::Barbecue),
    ("barbecuepropane", ObjectKind::Barbecue),
    ("fireplace", ObjectKind::Fireplace),
];
const CAMPFIRE_CONTAINER: &str = "campfire";
const CAMPFIRE_EXCEPTIONS: [&str; 3] = ["camping_01_04", "camping_01_05", "camping_01_06"];
const BRAZIER_CONTAINER: &str = "brazier";
const WASHER_DRYER_ISO_TYPE: &str = "IsoCombinationWasherDryer";
const LATE_CONTAINER_KINDS: [(&str, ObjectKind); 7] = [
    ("clothingdryer", ObjectKind::ClothingDryer),
    ("clothingwasher", ObjectKind::ClothingWasher),
    ("woodstove", ObjectKind::Fireplace),
    ("stove", ObjectKind::Stove),
    ("toaster", ObjectKind::Stove),
    ("coffeemaker", ObjectKind::Stove),
    ("microwave", ObjectKind::Stove),
];
const SIGNAL_KINDS: [(&str, ObjectKind); 2] =
    [("radio", ObjectKind::Radio), ("tv", ObjectKind::Television)];
const MANNEQUIN_NAME: &str = "Mannequin";

/// O4: the role of a sprite (the intact window's sprite for a window variant, O2).
pub fn tile_role(sprites: &TileSprites, key: SpriteKey) -> TileRole {
    let sprite = sprites.sprite(key);
    let rule = &sprites.rule;
    let type_name = sprite.object_type.map(|t| crate::tiles::OBJECT_TYPES[t]);
    let typed = |pairs: &[(&str, ObjectKind)]| {
        type_name.and_then(|t| pairs.iter().find(|(n, _)| *n == t).map(|(_, k)| *k))
    };
    let flagged_container = if sprites.has(key, rule.container) {
        sprite.property("container")
    } else {
        None
    };
    let container_kind = |pairs: &[(&str, ObjectKind)]| {
        flagged_container.and_then(|c| pairs.iter().find(|(n, _)| *n == c).map(|(_, k)| *k))
    };
    if let Some(kind) = typed(&EARLY_TYPE_KINDS) {
        return TileRole::Object(kind);
    }
    if sprites.has(key, rule.window_w) || sprites.has(key, rule.window_n) {
        return TileRole::Object(ObjectKind::Window);
    }
    if sprites.has(key, rule.frame_w) || sprites.has(key, rule.frame_n) {
        return TileRole::WindowFrame;
    }
    if let Some(kind) = container_kind(&EARLY_CONTAINER_KINDS) {
        return TileRole::Object(kind);
    }
    let is_campfire = flagged_container == Some(CAMPFIRE_CONTAINER)
        && !CAMPFIRE_EXCEPTIONS.contains(&sprites.name(key));
    if is_campfire || sprite.property("container") == Some(BRAZIER_CONTAINER) {
        return TileRole::Object(ObjectKind::Fireplace);
    }
    if sprite.property("IsoType") == Some(WASHER_DRYER_ISO_TYPE) {
        return TileRole::Object(ObjectKind::CombinationWasherDryer);
    }
    if let Some(kind) = container_kind(&LATE_CONTAINER_KINDS) {
        return TileRole::Object(kind);
    }
    if let Some(kind) = typed(&LATE_TYPE_KINDS) {
        return TileRole::Object(kind);
    }
    later_roles(sprites, key, type_name)
}

/// O4, from the `signal` property on.
fn later_roles(sprites: &TileSprites, key: SpriteKey, type_name: Option<&str>) -> TileRole {
    let sprite = sprites.sprite(key);
    if let Some(signal) = sprite.property("signal") {
        return SIGNAL_KINDS
            .iter()
            .find(|(n, _)| *n == signal)
            .map_or(TileRole::Nothing, |(_, k)| TileRole::Object(*k));
    }
    if sprite.property("CounterTop").is_some() {
        return TileRole::CounterTop;
    }
    if sprites.has(key, sprites.rule.wall_overlay) {
        return TileRole::WallOverlay;
    }
    if sprites.has(key, sprites.rule.floor_overlay) {
        return TileRole::FloorOverlay;
    }
    if sprite.property("CustomName") == Some(MANNEQUIN_NAME) {
        return TileRole::Object(ObjectKind::Mannequin);
    }
    if type_name == Some("tree") {
        return TileRole::Object(ObjectKind::Tree);
    }
    TileRole::Object(ObjectKind::Plain)
}
