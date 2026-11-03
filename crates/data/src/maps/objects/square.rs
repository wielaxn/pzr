//! The objects of one square, made tile by tile (spec map-files.md O1 to O15).

use super::kinds::{ObjectKind, TileRole, tile_role};
use super::sprites::{SpriteKey, TileSprites};

/// O13: container types that make no container.
const NO_CONTAINER_TYPES: [&str; 6] = [
    "fruitbusha",
    "fruitbushb",
    "fruitbushc",
    "fruitbushd",
    "fruitbushe",
    "corn",
];
/// O13: the second container of a sprite with the `Freezer` property.
const FREEZER_CONTAINER: &str = "freezer";
/// O9: curtain tiles with index modulo 8 below 4 are closed and show the sprite 4 indices later.
const CURTAIN_INDEX_PERIOD: i32 = 8;
const CLOSED_CURTAIN_INDICES: i32 = 4;
const OPEN_CURTAIN_OFFSET: i32 = 4;
/// O12: trees of this tileset prefix need a natural floor, named with the second prefix.
const VEGETATION_TREE_PREFIX: &str = "vegetation_trees";
const NATURAL_FLOOR_PREFIX: &str = "blends_natural";
/// O10: garage door values that count as a wall for overlays, and the value from which an open one still does.
const GARAGE_DOOR_VALUES: std::ops::RangeInclusive<i32> = 1..=6;
const OPEN_GARAGE_DOOR_LOWEST: i32 = 4;

/// An object on a square.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MapObject {
    /// The sprite the rules use (the intact window for a window variant, O2).
    pub sprite: SpriteKey,
    /// O2, O9: the sprite shown when it differs from `sprite`.
    pub shown: Option<SpriteKey>,
    /// O15: the placed tile.
    pub tile: SpriteKey,
    pub kind: ObjectKind,
    /// O15: attached sprites in attach order.
    pub attached: Vec<SpriteKey>,
    /// O13: container types.
    pub containers: Vec<String>,
    /// O6: in the square's special list.
    pub special: bool,
}

impl MapObject {
    fn new(sprite: SpriteKey, kind: ObjectKind, tile: SpriteKey) -> MapObject {
        MapObject {
            sprite,
            shown: None,
            tile,
            kind,
            attached: Vec::new(),
            containers: Vec::new(),
            special: false,
        }
    }

    /// `getSprite()`: the shown sprite.
    pub fn visible_sprite(&self) -> SpriteKey {
        self.shown.unwrap_or(self.sprite)
    }
}

/// The objects of a square in square order.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SquareObjects {
    pub objects: Vec<MapObject>,
}

impl SquareObjects {
    /// O1 to O13: places one tile (a sprite of the table).
    pub fn place_tile(&mut self, sprites: &mut TileSprites, tile: SpriteKey) {
        let variant = sprites.window_variant(tile);
        let sprite = variant.map_or(tile, |v| v.intact);
        if self.replace_floor(sprites, sprite) {
            return;
        }
        let kind = match tile_role(sprites, sprite) {
            TileRole::Object(kind) => kind,
            TileRole::Nothing => return,
            TileRole::WindowFrame => match self.wall_for_frame(sprites, sprite) {
                Some(wall) => return self.objects[wall].attached.push(sprite),
                None => ObjectKind::WindowFrame,
            },
            TileRole::CounterTop => {
                match self.last(|o| sprites.property(o.sprite, "CountertopAttach").is_some()) {
                    Some(host) => return self.objects[host].attached.push(sprite),
                    None => ObjectKind::Plain,
                }
            }
            TileRole::WallOverlay => match self.wall_overlay_host(sprites, sprite) {
                Some(host) => return self.objects[host].attached.push(sprite),
                None => ObjectKind::Plain,
            },
            TileRole::FloorOverlay => {
                if let Some(floor) = self.floor(sprites) {
                    self.objects[floor].attached.push(sprite);
                }
                return;
            }
        };
        if kind == ObjectKind::Tree && !self.make_room_for_tree(sprites, sprite) {
            return;
        }
        let object = make_object(sprites, sprite, kind, tile, variant.is_some());
        self.add(sprites, object);
    }

    /// O3: a diamond floor placed on a diamond floor replaces the floor's sprite and attachments (true: nothing
    /// more to do), or, when the old floor is an entity sprite, removes the old floor.
    fn replace_floor(&mut self, sprites: &TileSprites, sprite: SpriteKey) -> bool {
        let rule = sprites.rule;
        let is_diamond_floor = sprites.has(sprite, rule.solid_floor)
            && sprites.has(sprite, rule.diamond_floor)
            && !sprites.has(sprite, rule.transparent_floor);
        let Some(floor) = self.floor(sprites).filter(|_| is_diamond_floor) else {
            return false;
        };
        let old = self.objects[floor].sprite;
        if !sprites.has(old, rule.diamond_floor) {
            return false;
        }
        if sprites.has(old, rule.entity_script) {
            self.objects.remove(floor);
            return false;
        }
        self.objects[floor].attached.clear();
        self.objects[floor].sprite = sprite;
        true
    }

    /// O12: a vegetation tree needs a natural floor; a tree replaces an earlier tree. False: the tree is dropped.
    fn make_room_for_tree(&mut self, sprites: &TileSprites, sprite: SpriteKey) -> bool {
        if sprites.name(sprite).starts_with(VEGETATION_TREE_PREFIX) {
            let natural = self.floor(sprites).is_some_and(|f| {
                sprites
                    .name(self.objects[f].sprite)
                    .starts_with(NATURAL_FLOOR_PREFIX)
            });
            if !natural {
                return false;
            }
        }
        if let Some(earlier) = self.objects.iter().position(|o| o.kind == ObjectKind::Tree) {
            self.objects.remove(earlier);
        }
        true
    }

    /// O6: wall-like objects go just before the last door; others at the end, where doors, windows and curtains
    /// enter the special list.
    fn add(&mut self, sprites: &TileSprites, mut object: MapObject) {
        let rule = sprites.rule;
        let is_door =
            |key| sprites.is_type(key, rule.type_door_n) || sprites.is_type(key, rule.type_door_w);
        let key = object.sprite;
        let wall_like = !is_door(key)
            && (sprites.has(key, rule.cut_w)
                || sprites.has(key, rule.cut_n)
                || sprites.is_type(key, rule.type_door_frame_n)
                || sprites.is_type(key, rule.type_door_frame_w)
                || sprites.property(key, "TreatAsWallOrder").is_some());
        let last_door = self.objects.iter().rposition(|o| is_door(o.sprite));
        match last_door.filter(|_| wall_like) {
            Some(door) => self.objects.insert(door, object),
            None => {
                object.special = object.kind.is_special();
                self.objects.push(object);
            }
        }
    }

    /// The floor: the first object whose sprite has `solidfloor`.
    fn floor(&self, sprites: &TileSprites) -> Option<usize> {
        self.first(|o| sprites.has(o.sprite, sprites.rule.solid_floor))
    }

    fn first(&self, test: impl Fn(&MapObject) -> bool) -> Option<usize> {
        self.objects.iter().position(test)
    }

    fn last(&self, test: impl Fn(&MapObject) -> bool) -> Option<usize> {
        self.objects.iter().rposition(test)
    }

    /// O7: the last wall with a cut on the frame's side.
    fn wall_for_frame(&self, sprites: &TileSprites, frame: SpriteKey) -> Option<usize> {
        let rule = sprites.rule;
        let west = sprites.has(frame, rule.frame_w);
        let north = sprites.has(frame, rule.frame_n);
        self.last(|o| {
            sprites.is_type(o.sprite, rule.type_wall)
                && ((west && sprites.has(o.sprite, rule.cut_w))
                    || (north && sprites.has(o.sprite, rule.cut_n)))
        })
    }

    /// O10: the object a wall overlay attaches to.
    fn wall_overlay_host(&self, sprites: &TileSprites, overlay: SpriteKey) -> Option<usize> {
        let rule = sprites.rule;
        if sprites.has(overlay, rule.attached_se) {
            return self.first(|o| sprites.has(o.sprite, rule.wall_se));
        }
        if sprites.has(overlay, rule.attached_w) {
            return self.side_wall_host(sprites, false);
        }
        if sprites.has(overlay, rule.attached_n) {
            return self.side_wall_host(sprites, true);
        }
        self.last(|o| sprites.has(o.sprite, rule.cut_w) || sprites.has(o.sprite, rule.cut_n))
    }

    /// O10, one side: a cut wall that is not a south-east wall, else a special window of that side, else a
    /// closed (or open enough) garage door of that side.
    fn side_wall_host(&self, sprites: &TileSprites, north: bool) -> Option<usize> {
        let rule = sprites.rule;
        let (cut, frame, door) = if north {
            (rule.cut_n, rule.frame_n, rule.type_door_n)
        } else {
            (rule.cut_w, rule.frame_w, rule.type_door_w)
        };
        self.first(|o| sprites.has(o.sprite, cut) && !sprites.has(o.sprite, rule.wall_se))
            .or_else(|| {
                self.first(|o| {
                    o.kind == ObjectKind::Window
                        && o.special
                        && sprites.has(o.sprite, frame)
                        && sprites.has(o.sprite, rule.window_n) == north
                })
            })
            .or_else(|| {
                self.first(|o| {
                    o.kind == ObjectKind::Door
                        && sprites.is_type(o.sprite, door)
                        && garage_door_counts_as_wall(sprites, o.sprite)
                })
            })
    }

    /// O14: after all tiles, objects with a stack replacement offset take the sprite that many ids further.
    pub fn apply_stack_replacements(&mut self, sprites: &TileSprites) {
        for object in &mut self.objects {
            let offset = sprites.integer_property(object.sprite, "StackReplaceTileOffset");
            if offset == 0 {
                continue;
            }
            let id = sprites.sprite(object.sprite).id.checked_add(offset);
            if let Some(replacement) = id.and_then(|id| sprites.with_id(id)) {
                object.sprite = replacement;
            }
        }
    }
}

/// O10: a garage door part with a value 1 to 6 that is closed, or open with a value of 4 or more.
fn garage_door_counts_as_wall(sprites: &TileSprites, door: SpriteKey) -> bool {
    let value = sprites.integer_property(door, "GarageDoor");
    GARAGE_DOOR_VALUES.contains(&value)
        && (!sprites.has(door, sprites.rule.open) || value >= OPEN_GARAGE_DOOR_LOWEST)
}

/// The object a tile makes: O2 (the variant window shows the placed tile), O5, O9, O13.
fn make_object(
    sprites: &mut TileSprites,
    sprite: SpriteKey,
    kind: ObjectKind,
    tile: SpriteKey,
    is_window_variant: bool,
) -> MapObject {
    let mut object = MapObject::new(sprite, kind, tile);
    if kind == ObjectKind::Window {
        if is_window_variant {
            object.shown = Some(tile);
        }
        sprites.make_window(sprite);
    }
    if kind == ObjectKind::Curtain {
        object.shown = open_curtain_sprite(sprites, sprite);
    }
    object.containers = containers_of(sprites, sprite);
    object
}

/// O9: a closed curtain tile shows the sprite four indices later.
fn open_curtain_sprite(sprites: &TileSprites, curtain: SpriteKey) -> Option<SpriteKey> {
    let index: i32 = sprites
        .name(curtain)
        .rsplit_once('_')?
        .1
        .trim()
        .parse()
        .ok()?;
    let closed = index.rem_euclid(CURTAIN_INDEX_PERIOD) < CLOSED_CURTAIN_INDICES;
    closed
        .then(|| sprites.offset_sprite(curtain, OPEN_CURTAIN_OFFSET))
        .flatten()
}

/// O13.
fn containers_of(sprites: &TileSprites, sprite: SpriteKey) -> Vec<String> {
    let mut containers = Vec::new();
    if sprites.has(sprite, sprites.rule.container)
        && let Some(kind) = sprites.property(sprite, "container")
        && !NO_CONTAINER_TYPES.contains(&kind)
    {
        containers.push(kind.to_owned());
    }
    if sprites.property(sprite, "Freezer").is_some() {
        containers.push(FREEZER_CONTAINER.to_owned());
    }
    containers
}
