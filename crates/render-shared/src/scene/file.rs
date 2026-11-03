//! Reading a scene file (docs/dev/tool-formats.md, section 1.1) with its documented defaults.

use std::collections::BTreeMap;
use std::path::Path;

use serde_json::{Map, Value};

use super::objects::{ExtraTile, Probe, SceneObject, SceneObjectKind, VisRequest};
use super::shot::{PhaseSpec, PlayerMode, ShotSettings};
use super::{Facing, SceneError};

const DEFAULT_SETTLE_FRAMES: u32 = 300;
const DEFAULT_PLACE_IN_SQUARE: f64 = 0.5;
const DEFAULT_ZOOM: f64 = 1.0;
const DEFAULT_HOUR: f64 = 12.0;
const DEFAULT_WEATHER: &str = "clear";

/// One scene file as read: the settings every shot starts from, what it places, and its phases.
#[derive(Debug, Clone)]
pub struct SceneFile {
    /// The scene name: the `name` key, else the file stem.
    pub name: String,
    pub settings: ShotSettings,
    pub settle_frames: u32,
    pub objects: Vec<SceneObject>,
    pub probes: Vec<Probe>,
    pub vis: Option<VisRequest>,
    pub phases: Vec<PhaseSpec>,
    /// Game debug options by name.
    pub debug_options: BTreeMap<String, bool>,
    /// `ClimateManager` float overrides by name (scene key `climate`).
    pub climate: BTreeMap<String, f64>,
    /// The file's own keys, kept for the sidecar's resolved scene.
    pub raw: Map<String, Value>,
}

impl SceneFile {
    /// Reads a scene file from disk; the file stem is the default name.
    pub fn from_path(path: &Path) -> Result<SceneFile, SceneError> {
        let label = path.display().to_string();
        let text = std::fs::read_to_string(path)
            .map_err(|e| SceneError::new(format!("cannot read {label}: {e}")))?;
        let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("scene");
        SceneFile::parse(&text, stem).map_err(|e| e.in_file(&label))
    }

    /// Reads scene file text; `default_name` is used when the file has no `name`.
    pub fn parse(text: &str, default_name: &str) -> Result<SceneFile, SceneError> {
        let value: Value = serde_json::from_str(text)
            .map_err(|e| SceneError::new(format!("invalid JSON: {e}")))?;
        let Value::Object(raw) = value else {
            return Err(SceneError::new("a scene file is a JSON object"));
        };
        let settings = read_settings(&raw)?;
        let scene_level = settings.z;
        Ok(SceneFile {
            name: string_or(&raw, "name", default_name),
            settle_frames: whole_or(&raw, "settle_frames", i64::from(DEFAULT_SETTLE_FRAMES))?
                as u32,
            objects: read_list(&raw, "objects", |v| read_object(v, scene_level))?,
            probes: read_list(&raw, "probes", |v| read_probe(v, scene_level))?,
            vis: raw
                .get("vis")
                .map(|v| read_vis(v, scene_level))
                .transpose()?,
            phases: read_list(&raw, "phases", |v| read_phase(v, scene_level))?,
            debug_options: read_flags(&raw, "debug_options")?,
            climate: read_numbers(&raw, "climate")?,
            settings,
            raw,
        })
    }
}

fn read_settings(raw: &Map<String, Value>) -> Result<ShotSettings, SceneError> {
    let player = match string_or(raw, "player", "hidden").as_str() {
        "hidden" => PlayerMode::Hidden,
        "visible" => PlayerMode::Visible,
        other => return Err(SceneError::new(format!("unknown player mode {other:?}"))),
    };
    Ok(ShotSettings {
        x: whole_or(raw, "x", 0)? as i32,
        y: whole_or(raw, "y", 0)? as i32,
        z: whole_or(raw, "z", 0)? as i32,
        ox: number_or(raw, "ox", DEFAULT_PLACE_IN_SQUARE)?,
        oy: number_or(raw, "oy", DEFAULT_PLACE_IN_SQUARE)?,
        facing: Facing::parse(&string_or(raw, "facing", "S"))?,
        zoom: number_or(raw, "zoom", DEFAULT_ZOOM)?,
        hour: number_or(raw, "hour", DEFAULT_HOUR)?,
        weather: string_or(raw, "weather", DEFAULT_WEATHER),
        ui: raw.get("ui").and_then(Value::as_bool).unwrap_or(false),
        player,
    })
}

fn read_object(value: &Value, scene_level: i32) -> Result<SceneObject, SceneError> {
    let map = value
        .as_object()
        .ok_or_else(|| SceneError::new("an object entry is a JSON object"))?;
    let kind_name = string_or(map, "kind", "");
    let arg = string_or(map, "arg", "");
    let kind = match kind_name.as_str() {
        "zombie" => {
            let (outfit, numbers) = split_arg(&arg)?;
            SceneObjectKind::Zombie {
                outfit,
                at: place_in_square(&numbers),
            }
        }
        "item" => {
            let (full_type, numbers) = split_arg(&arg)?;
            let height = numbers.get(2).copied().unwrap_or(0.0);
            SceneObjectKind::Item {
                full_type,
                at: place_in_square(&numbers),
                height,
            }
        }
        "tile" => SceneObjectKind::Tile { sprite: arg },
        other => SceneObjectKind::Other {
            kind: other.to_owned(),
        },
    };
    Ok(SceneObject {
        kind_name,
        x: whole_or(map, "x", 0)? as i32,
        y: whole_or(map, "y", 0)? as i32,
        z: whole_or(map, "z", i64::from(scene_level))? as i32,
        kind,
    })
}

/// `Name` or `Name@a,b,c`: the name and the numbers after the `@`.
fn split_arg(arg: &str) -> Result<(String, Vec<f64>), SceneError> {
    let Some((name, numbers)) = arg.split_once('@') else {
        return Ok((arg.to_owned(), Vec::new()));
    };
    let parsed = numbers
        .split(',')
        .map(|n| {
            n.trim()
                .parse::<f64>()
                .map_err(|_| SceneError::new(format!("bad number {n:?} in {arg:?}")))
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok((name.to_owned(), parsed))
}

fn place_in_square(numbers: &[f64]) -> (f64, f64) {
    (
        numbers.first().copied().unwrap_or(DEFAULT_PLACE_IN_SQUARE),
        numbers.get(1).copied().unwrap_or(DEFAULT_PLACE_IN_SQUARE),
    )
}

fn read_probe(value: &Value, scene_level: i32) -> Result<Probe, SceneError> {
    let map = value
        .as_object()
        .ok_or_else(|| SceneError::new("a probe is a JSON object"))?;
    Ok(Probe {
        label: string_or(map, "label", ""),
        x: whole_or(map, "x", 0)? as i32,
        y: whole_or(map, "y", 0)? as i32,
        z: whole_or(map, "z", i64::from(scene_level))? as i32,
    })
}

fn read_vis(value: &Value, scene_level: i32) -> Result<VisRequest, SceneError> {
    let map = value
        .as_object()
        .ok_or_else(|| SceneError::new("`vis` is a JSON object"))?;
    Ok(VisRequest {
        radius: whole_or(map, "radius", 0)? as i32,
        lowest_level: whole_or(map, "zmin", i64::from(scene_level))? as i32,
        highest_level: whole_or(map, "zmax", i64::from(scene_level))? as i32,
    })
}

fn read_phase(value: &Value, scene_level: i32) -> Result<PhaseSpec, SceneError> {
    let map = value
        .as_object()
        .ok_or_else(|| SceneError::new("a phase is a JSON object"))?;
    let tiles = read_list(map, "tiles", |t| read_extra_tile(t, scene_level))?;
    let player = match map.get("player").and_then(Value::as_str) {
        None => None,
        Some("hidden") => Some(PlayerMode::Hidden),
        Some("visible") => Some(PlayerMode::Visible),
        Some(other) => return Err(SceneError::new(format!("unknown player mode {other:?}"))),
    };
    Ok(PhaseSpec {
        name: string_or(map, "name", ""),
        zoom: optional_number(map, "zoom")?,
        ox: optional_number(map, "ox")?,
        oy: optional_number(map, "oy")?,
        player,
        tiles,
    })
}

fn read_extra_tile(value: &Value, scene_level: i32) -> Result<ExtraTile, SceneError> {
    let map = value
        .as_object()
        .ok_or_else(|| SceneError::new("a phase tile is a JSON object"))?;
    Ok(ExtraTile {
        x: whole_or(map, "x", 0)? as i32,
        y: whole_or(map, "y", 0)? as i32,
        z: whole_or(map, "z", i64::from(scene_level))? as i32,
        sprite: string_or(map, "sprite", ""),
    })
}

fn read_list<T>(
    map: &Map<String, Value>,
    key: &str,
    read: impl Fn(&Value) -> Result<T, SceneError>,
) -> Result<Vec<T>, SceneError> {
    match map.get(key) {
        None | Some(Value::Null) => Ok(Vec::new()),
        Some(Value::Array(items)) => items.iter().map(read).collect(),
        Some(_) => Err(SceneError::new(format!("`{key}` is a list"))),
    }
}

fn read_flags(map: &Map<String, Value>, key: &str) -> Result<BTreeMap<String, bool>, SceneError> {
    let Some(Value::Object(entries)) = map.get(key) else {
        return Ok(BTreeMap::new());
    };
    entries
        .iter()
        .map(|(name, v)| {
            v.as_bool()
                .map(|b| (name.clone(), b))
                .ok_or_else(|| SceneError::new(format!("`{key}.{name}` is true or false")))
        })
        .collect()
}

fn read_numbers(map: &Map<String, Value>, key: &str) -> Result<BTreeMap<String, f64>, SceneError> {
    let Some(Value::Object(entries)) = map.get(key) else {
        return Ok(BTreeMap::new());
    };
    entries
        .iter()
        .map(|(name, v)| {
            v.as_f64()
                .map(|n| (name.clone(), n))
                .ok_or_else(|| SceneError::new(format!("`{key}.{name}` is a number")))
        })
        .collect()
}

fn string_or(map: &Map<String, Value>, key: &str, default: &str) -> String {
    map.get(key)
        .and_then(Value::as_str)
        .unwrap_or(default)
        .to_owned()
}

fn number_or(map: &Map<String, Value>, key: &str, default: f64) -> Result<f64, SceneError> {
    Ok(optional_number(map, key)?.unwrap_or(default))
}

fn optional_number(map: &Map<String, Value>, key: &str) -> Result<Option<f64>, SceneError> {
    match map.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(v) => v
            .as_f64()
            .map(Some)
            .ok_or_else(|| SceneError::new(format!("`{key}` is a number"))),
    }
}

fn whole_or(map: &Map<String, Value>, key: &str, default: i64) -> Result<i64, SceneError> {
    match map.get(key) {
        None | Some(Value::Null) => Ok(default),
        Some(v) => v
            .as_i64()
            .ok_or_else(|| SceneError::new(format!("`{key}` is a whole number"))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_minimal_scene_gets_the_documented_defaults() {
        let scene = SceneFile::parse(r#"{"x": 10, "y": 20}"#, "plain").unwrap();
        assert_eq!(scene.name, "plain");
        let s = scene.settings;
        assert_eq!((s.x, s.y, s.z), (10, 20, 0));
        assert_eq!((s.ox, s.oy, s.zoom, s.hour), (0.5, 0.5, 1.0, 12.0));
        assert_eq!(s.facing, Facing::South);
        assert_eq!(s.player, PlayerMode::Hidden);
        assert_eq!(scene.settle_frames, 300);
        assert!(scene.objects.is_empty() && scene.phases.is_empty() && scene.vis.is_none());
    }

    #[test]
    fn objects_read_their_place_inside_the_square() {
        let text = r#"{"x": 1, "y": 2, "z": 1, "objects": [
            {"kind": "zombie", "x": 3, "y": 4, "arg": "Generic_Male@0.25,0.75"},
            {"kind": "item", "x": 5, "y": 6, "z": 0, "arg": "Base.Axe@0.1,0.2,0.45"},
            {"kind": "tile", "x": 7, "y": 8, "arg": "walls_01_0"}]}"#;
        let scene = SceneFile::parse(text, "s").unwrap();
        let [zombie, item, tile] = &scene.objects[..] else {
            panic!("three objects")
        };
        assert_eq!(
            zombie.kind,
            SceneObjectKind::Zombie {
                outfit: "Generic_Male".into(),
                at: (0.25, 0.75)
            }
        );
        assert_eq!(zombie.z, 1, "an object's level defaults to the scene's");
        assert_eq!(
            item.kind,
            SceneObjectKind::Item {
                full_type: "Base.Axe".into(),
                at: (0.1, 0.2),
                height: 0.45
            }
        );
        assert_eq!(item.z, 0);
        assert_eq!(
            tile.kind,
            SceneObjectKind::Tile {
                sprite: "walls_01_0".into()
            }
        );
    }

    #[test]
    fn phases_keep_only_the_fields_they_replace() {
        let text = r#"{"x": 1, "y": 2, "phases": [{"name": "a"}, {"name": "b", "zoom": 2.0, "tiles": [{"x": 1, "y": 3, "sprite": "t_0"}]}]}"#;
        let scene = SceneFile::parse(text, "s").unwrap();
        assert_eq!(scene.phases[0].zoom, None);
        assert_eq!(scene.phases[1].zoom, Some(2.0));
        assert_eq!(
            scene.phases[1].tiles[0],
            ExtraTile {
                x: 1,
                y: 3,
                z: 0,
                sprite: "t_0".into()
            }
        );
    }

    #[test]
    fn the_vis_levels_default_to_the_scene_level() {
        let scene = SceneFile::parse(r#"{"z": 1, "vis": {"radius": 5}}"#, "s").unwrap();
        assert_eq!(
            scene.vis,
            Some(VisRequest {
                radius: 5,
                lowest_level: 1,
                highest_level: 1
            })
        );
    }

    #[test]
    fn a_wrong_kind_of_value_is_an_error_naming_the_key() {
        let error = SceneFile::parse(r#"{"x": "ten"}"#, "s").unwrap_err();
        assert!(error.message.contains("`x`"), "{error}");
    }
}
