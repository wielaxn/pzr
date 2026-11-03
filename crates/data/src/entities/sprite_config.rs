//! The `SpriteConfig` component: the tiles an object has in each direction (spec entity-components.md C3).

use crate::items::read_integer;
use crate::script::{Block, nested_entries, split_list, trim_script};

/// C3: the face numbers by id (ignoring case); `single` shares number 0 with `n`.
const FACE_IDS: [(&str, usize); 7] = [
    ("n", 0),
    ("w", 1),
    ("s", 2),
    ("e", 3),
    ("n_open", 4),
    ("w_open", 5),
    ("single", 0),
];
pub const FACE_COUNT: usize = 6;
const SINGLE_FACE_ID: &str = "single";
const FACE_BLOCK: &str = "face";
const LAYER_BLOCK: &str = "layer";
const ROW_KEY: &str = "row";

/// C3 defaults and fallbacks.
const DEFAULT_HEALTH: i32 = -1;
const DEFAULT_SKILL_BASE_HEALTH: i32 = 20;
const BAD_LIGHT_RADIUS: i32 = 10;
const DEFAULT_BREAK_SOUND: &str = "BreakObject";
const TAG_LIST_MARK: &str = "tags";

/// One cell of a row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Tile {
    /// A sprite name (the empty name for a blank row).
    Sprite(String),
    /// `true` or `false`: no sprite; `blocks` says whether the square is blocked.
    EmptySpace { blocks: bool },
}

impl Tile {
    /// C3: `true` or `false` in any case is an empty space, anything else a sprite name.
    fn from_word(word: &str) -> Tile {
        if word.eq_ignore_ascii_case("true") {
            Tile::EmptySpace { blocks: true }
        } else if word.eq_ignore_ascii_case("false") {
            Tile::EmptySpace { blocks: false }
        } else {
            Tile::Sprite(word.to_owned())
        }
    }

    /// `getTileName`: none for an empty space.
    pub fn sprite_name(&self) -> Option<&str> {
        match self {
            Tile::Sprite(name) => Some(name),
            Tile::EmptySpace { .. } => None,
        }
    }
}

/// The rows of one z level.
pub type Layer = Vec<Vec<Tile>>;

/// One facing of the object.
#[derive(Debug, Clone, PartialEq)]
pub struct Face {
    /// Lower case; `single` is kept.
    pub name: String,
    pub layers: Vec<Layer>,
    pub light_offset: [i32; 3],
}

impl Face {
    /// The widest row, in tiles.
    pub fn width(&self) -> usize {
        self.layers
            .iter()
            .flatten()
            .map(Vec::len)
            .max()
            .unwrap_or(0)
    }

    /// The tallest layer, in rows.
    pub fn height(&self) -> usize {
        self.layers.iter().map(Vec::len).max().unwrap_or(0)
    }

    fn sprite_names(&self) -> impl Iterator<Item = &str> {
        self.layers
            .iter()
            .flatten()
            .flatten()
            .filter_map(Tile::sprite_name)
    }
}

/// The sprite config of an entity as the dump shows it.
#[derive(Debug, Clone, PartialEq)]
pub struct SpriteConfig {
    pub faces: [Option<Face>; FACE_COUNT],
    /// A `single` face was read: later faces are ignored.
    pub single_face_read: bool,
    /// Tile names of the faces, kept across definitions (C3 "A second definition").
    pub tile_names: Vec<String>,
    pub has_duplicate_tile: bool,
    pub health: i32,
    pub skill_base_health: i32,
    pub bonus_health: i32,
    pub light_radius: i32,
    pub is_prop: bool,
    pub is_pole: bool,
    pub dont_need_frame: bool,
    pub need_window_frame: bool,
    pub is_thumpable: bool,
    pub need_to_be_against_wall: bool,
    pub can_be_padlocked: bool,
    pub lightsource_item: Option<String>,
    pub lightsource_tag_item: Option<Vec<String>>,
    pub lightsource_fuel: Option<String>,
    pub debug_item: Option<String>,
    pub on_create: Option<String>,
    pub on_is_valid: Option<String>,
    pub timed_action_on_is_valid: Option<String>,
    pub corner_sprite: Option<String>,
    pub break_sound: String,
    pub previous_stages: Vec<String>,
}

impl Default for SpriteConfig {
    fn default() -> Self {
        SpriteConfig {
            faces: Default::default(),
            single_face_read: false,
            tile_names: Vec::new(),
            has_duplicate_tile: false,
            health: DEFAULT_HEALTH,
            skill_base_health: DEFAULT_SKILL_BASE_HEALTH,
            bonus_health: 0,
            light_radius: 0,
            is_prop: false,
            is_pole: false,
            dont_need_frame: false,
            need_window_frame: false,
            is_thumpable: true,
            need_to_be_against_wall: false,
            can_be_padlocked: false,
            lightsource_item: None,
            lightsource_tag_item: None,
            lightsource_fuel: None,
            debug_item: None,
            on_create: None,
            on_is_valid: None,
            timed_action_on_is_valid: None,
            corner_sprite: None,
            break_sound: DEFAULT_BREAK_SOUND.to_owned(),
            previous_stages: Vec::new(),
        }
    }
}

fn face_number(id: &str) -> Option<usize> {
    FACE_IDS
        .iter()
        .find(|(name, _)| name.eq_ignore_ascii_case(id))
        .map(|(_, number)| *number)
}

/// C3: a number read as a signed 32-bit decimal, or the key's fallback.
fn integer_or(value: &str, fallback: i32) -> i32 {
    read_integer(trim_script(value)).unwrap_or(fallback)
}

fn flag(value: &str) -> bool {
    value.eq_ignore_ascii_case("true")
}

impl SpriteConfig {
    /// C3: reads one `SpriteConfig` block. The block's own entries are read after each child block that is not a
    /// face with an unknown id, and never when there is no child block. A bad light offset is an error.
    pub fn apply_block(&mut self, block: &Block<'_>) -> Result<(), String> {
        for child in block.children() {
            let mut readable = true;
            if child.kind().eq_ignore_ascii_case(FACE_BLOCK) && !self.single_face_read {
                readable = self.read_face(child)?;
            }
            if readable {
                self.apply_entries(block);
            }
        }
        self.finish_reading();
        Ok(())
    }

    /// Returns false for a face with an id that is not in the list (the child is skipped).
    fn read_face(&mut self, block: &Block<'_>) -> Result<bool, String> {
        let id = block.name().to_ascii_lowercase();
        let Some(number) = face_number(&id) else {
            return Ok(false);
        };
        let face = read_face_contents(&id, block)?;
        self.faces[number] = Some(face);
        if id == SINGLE_FACE_ID {
            self.single_face_read = true;
        }
        Ok(true)
    }

    fn apply_entries(&mut self, block: &Block<'_>) {
        for (key, value) in nested_entries(block) {
            self.apply_entry(&key.to_ascii_lowercase(), value);
        }
    }

    fn apply_entry(&mut self, key: &str, value: &str) {
        let text = || value.to_owned();
        match key {
            "health" => self.health = integer_or(value, -1),
            "skillbasehealth" => self.skill_base_health = integer_or(value, 0),
            "bonushealth" => self.bonus_health = integer_or(value, 0),
            "lightradius" => self.light_radius = integer_or(value, BAD_LIGHT_RADIUS),
            "isprop" => self.is_prop = flag(value),
            "ispole" => self.is_pole = flag(value),
            "dontneedframe" => self.dont_need_frame = flag(value),
            "needwindowframe" => self.need_window_frame = flag(value),
            "isthumpable" => self.is_thumpable = flag(value),
            "needtobeagainstwall" => self.need_to_be_against_wall = flag(value),
            "canbepadlocked" => self.can_be_padlocked = flag(value),
            "lightsourceitem" => self.set_lightsource_item(value),
            "lightsourcefuel" => self.lightsource_fuel = Some(text()),
            "debugitem" => self.debug_item = Some(text()),
            "oncreate" => self.on_create = Some(text()),
            "onisvalid" => self.on_is_valid = Some(text()),
            "timedactiononisvalid" => self.timed_action_on_is_valid = Some(text()),
            "corner" => self.corner_sprite = Some(text()),
            "breaksound" => self.break_sound = text(),
            "previousstage" => self
                .previous_stages
                .extend(split_list(value).into_iter().map(str::to_owned)),
            _ => {}
        }
    }

    /// C3: a value that contains the text `tags` anywhere is a tag list, kept apart from the item.
    fn set_lightsource_item(&mut self, value: &str) {
        if !value.contains(TAG_LIST_MARK) {
            self.lightsource_item = Some(value.to_owned());
            return;
        }
        let stripped = value.replace("tags[", "").replace(']', "");
        let tags = split_list(&stripped)
            .into_iter()
            .map(|t| trim_script(t).to_owned())
            .collect();
        self.lightsource_tag_item = Some(tags);
    }

    /// C3 "After reading": a `single` face drops every other face; the tile names are collected in face, layer,
    /// row, tile order; a name seen twice marks the config invalid.
    fn finish_reading(&mut self) {
        if self.single_face_read {
            for face in self.faces.iter_mut().skip(1) {
                *face = None;
            }
        }
        let mut seen_now: Vec<&str> = Vec::new();
        let mut duplicate = false;
        for name in self.faces.iter().flatten().flat_map(Face::sprite_names) {
            if seen_now.contains(&name) {
                duplicate = true;
            } else {
                seen_now.push(name);
            }
        }
        let new_names: Vec<String> = seen_now
            .into_iter()
            .filter(|name| !self.tile_names.iter().any(|n| n == name))
            .map(str::to_owned)
            .collect();
        self.tile_names.extend(new_names);
        self.has_duplicate_tile |= duplicate;
    }

    pub fn face_count(&self) -> usize {
        self.faces.iter().flatten().count()
    }

    /// `isSingleFace`.
    pub fn is_single_face(&self) -> bool {
        self.single_face_read
    }

    /// `isMultiTile`: more than one face, or any face wider or taller than one tile.
    pub fn is_multi_tile(&self) -> bool {
        self.face_count() > 1
            || self
                .faces
                .iter()
                .flatten()
                .any(|f| f.width() > 1 || f.height() > 1)
    }

    /// `isValid`: at least one face and no duplicate tile name.
    pub fn is_valid(&self) -> bool {
        self.face_count() > 0 && !self.has_duplicate_tile
    }
}

/// C3: a face with `row` entries of its own has them as its only layer; otherwise each `layer` block is a layer
/// and the `lightOffset` entries are read.
fn read_face_contents(id: &str, block: &Block<'_>) -> Result<Face, String> {
    let direct = rows_of(block);
    if !direct.is_empty() {
        return Ok(Face {
            name: id.to_owned(),
            layers: vec![direct],
            light_offset: [0; 3],
        });
    }
    let layers = block
        .children()
        .filter(|c| c.kind().eq_ignore_ascii_case(LAYER_BLOCK))
        .map(rows_of)
        .collect();
    Ok(Face {
        name: id.to_owned(),
        layers,
        light_offset: read_light_offset(block)?,
    })
}

fn read_light_offset(block: &Block<'_>) -> Result<[i32; 3], String> {
    let mut offset = [0; 3];
    for (key, value) in nested_entries(block) {
        let axis = match key.to_ascii_lowercase().as_str() {
            "lightoffsetx" => 0,
            "lightoffsety" => 1,
            "lightoffsetz" => 2,
            _ => continue,
        };
        offset[axis] =
            read_integer(value).ok_or_else(|| format!("{key} = {value} is not an integer"))?;
    }
    Ok(offset)
}

/// The `row` entries of a block, each cut at runs of white space into tiles; a blank row is one tile with the
/// empty name.
fn rows_of(block: &Block<'_>) -> Layer {
    nested_entries(block)
        .filter(|(key, _)| key.eq_ignore_ascii_case(ROW_KEY))
        .map(|(_, value)| {
            if value.is_empty() {
                return vec![Tile::Sprite(String::new())];
            }
            value.split_whitespace().map(Tile::from_word).collect()
        })
        .collect()
}

/// C10: a face of an overlay style is read like a sprite config face, without the `lightOffset` keys. None for an id
/// that is not in the list.
pub fn read_face_for_overlay(block: &Block<'_>) -> Option<Face> {
    let id = block.name().to_ascii_lowercase();
    face_number(&id)?;
    let direct = rows_of(block);
    let layers = if direct.is_empty() {
        block
            .children()
            .filter(|c| c.kind().eq_ignore_ascii_case(LAYER_BLOCK))
            .map(rows_of)
            .collect()
    } else {
        vec![direct]
    };
    Some(Face {
        name: id,
        layers,
        light_offset: [0; 3],
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::script::read_generic_block;

    fn config(text: &str) -> SpriteConfig {
        let source = format!("component SpriteConfig {{ {text} }}");
        let block = read_generic_block(&source).unwrap();
        let mut config = SpriteConfig::default();
        config.apply_block(&block).unwrap();
        config
    }

    #[test]
    fn faces_are_read_by_id_and_a_single_face_drops_the_others() {
        let c = config("face N { layer { row = a, } } face S { layer { row = b, } }");
        assert_eq!(c.face_count(), 2);
        assert!(c.is_multi_tile() && c.is_valid() && !c.is_single_face());
        let c = config(
            "face N { layer { row = a, } } face single { layer { row = b, } } face W { layer { row = c, } }",
        );
        assert!(c.is_single_face());
        assert_eq!(c.face_count(), 1);
        assert_eq!(c.faces[0].as_ref().unwrap().name, "single");
        assert_eq!(c.tile_names, ["b"]);
    }

    #[test]
    fn rows_are_cut_into_tiles_and_true_false_are_empty_spaces() {
        let c = config("face N { layer { row = a TRUE b, row = false, row, } }");
        let face = c.faces[0].as_ref().unwrap();
        assert_eq!((face.width(), face.height()), (3, 3));
        assert_eq!(face.layers[0][0][1], Tile::EmptySpace { blocks: true });
        assert_eq!(face.layers[0][1][0], Tile::EmptySpace { blocks: false });
        // A blank row is one tile with the empty name.
        assert_eq!(face.layers[0][2], vec![Tile::Sprite(String::new())]);
        assert_eq!(c.tile_names, ["a", "b", ""]);
    }

    #[test]
    fn direct_rows_hide_layer_blocks_and_light_offsets_need_layers() {
        let c = config("face N { row = a, layer { row = z, } }");
        assert_eq!(c.faces[0].as_ref().unwrap().layers.len(), 1);
        assert_eq!(c.tile_names, ["a"]);
        let c = config("face N { lightOffsetX = 3, lightOffsetZ = -1, layer { row = a, } }");
        assert_eq!(c.faces[0].as_ref().unwrap().light_offset, [3, 0, -1]);
        let c = config("face N { lightOffsetX = 3, row = a, }");
        assert_eq!(c.faces[0].as_ref().unwrap().light_offset, [0, 0, 0]);
    }

    #[test]
    fn a_bad_light_offset_is_an_error() {
        let block = read_generic_block(
            "component SpriteConfig { face N { lightOffsetY = x, layer { row = a, } } }",
        )
        .unwrap();
        assert!(SpriteConfig::default().apply_block(&block).is_err());
    }

    #[test]
    fn entries_are_read_once_per_child_block_and_never_without_one() {
        assert_eq!(config("health = 50,").health, -1);
        assert_eq!(config("health = 50,").skill_base_health, 20);
        assert_eq!(
            config("health = 50, face X { layer { row = a, } }").health,
            -1
        );
        let c = config(
            "health = 50, previousStage = x;y, face N { layer { row = a, } } face S { layer { row = b, } }",
        );
        assert_eq!(c.health, 50);
        assert_eq!(c.previous_stages, ["x", "y", "x", "y"]);
    }

    #[test]
    fn integers_booleans_and_text_follow_their_fallbacks() {
        let c = config(
            "health = 1.5, skillBaseHealth = abc, bonusHealth = +12, lightRadius = x, isProp = TRUE, \
             isThumpable = no, OnCreate =, breakSound = Boom, lightsourceItem = tags[a;b], Corner = c, \
             face N { layer { row = a, } }",
        );
        assert_eq!(
            (
                c.health,
                c.skill_base_health,
                c.bonus_health,
                c.light_radius
            ),
            (-1, 0, 12, 10)
        );
        assert!(c.is_prop && !c.is_thumpable);
        assert_eq!(c.on_create.as_deref(), Some(""));
        assert_eq!(c.break_sound, "Boom");
        assert_eq!(c.lightsource_item, None);
        assert_eq!(
            c.lightsource_tag_item.as_deref(),
            Some(&["a".to_owned(), "b".to_owned()][..])
        );
        assert_eq!(c.corner_sprite.as_deref(), Some("c"));
    }

    #[test]
    fn a_repeated_tile_name_makes_the_config_invalid_and_a_second_definition_adds_names() {
        let c = config("face N { layer { row = a, } } face S { layer { row = a, } }");
        assert!(!c.is_valid());
        assert_eq!(c.tile_names, ["a"]);
        assert!(!config("health = 5,").is_valid());
        let block =
            read_generic_block("component SpriteConfig { face N { layer { row = b, } } }").unwrap();
        let mut c = config("face N { layer { row = a, } }");
        c.apply_block(&block).unwrap();
        assert_eq!(c.tile_names, ["a", "b"]);
        assert!(c.is_valid());
    }
}
