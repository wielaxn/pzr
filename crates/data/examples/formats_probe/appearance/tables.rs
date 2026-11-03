//! The tables the game's Lua fills and the appearance rules take as input: body locations, default clothing, hair
//! definitions and the common hair colours. The harness reads them from an oracle dump of those tables (the
//! engine will get them from the Lua runtime).

use std::path::Path;

use pz_data::appearance::dressing::defaults::{DefaultClothing, GarmentForms};
use pz_data::appearance::dressing::locations::BodyLocations;
use pz_data::appearance::hair_choice::{HairColour, HaircutRestriction, OutfitHairRow};

/// Everything the dump holds.
pub struct Tables {
    pub locations: BodyLocations,
    pub defaults: DefaultClothing,
    pub restrictions: Vec<HaircutRestriction>,
    pub rows: Vec<OutfitHairRow>,
    pub common_colours: Vec<HairColour>,
}

/// The `out` lines of an explore run folder.
pub fn run_lines(run_folder: &Path) -> Result<Vec<String>, String> {
    let path = run_folder.join("snapshots.jsonl");
    let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut lines = Vec::new();
    for raw in text.lines() {
        if let Some(line) = out_text(raw) {
            lines.push(line);
        }
    }
    Ok(lines)
}

/// The text of a snapshot line of kind `out`, JSON string escapes decoded.
fn out_text(raw: &str) -> Option<String> {
    if !raw.contains("\"kind\":\"out\"") {
        return None;
    }
    let start = raw.find("\"text\":\"")? + "\"text\":\"".len();
    decode_json_string(&raw[start..])
}

/// Decodes a JSON string body up to its closing quote.
fn decode_json_string(body: &str) -> Option<String> {
    let mut out = String::new();
    let mut chars = body.chars();
    while let Some(c) = chars.next() {
        match c {
            '"' => return Some(out),
            '\\' => match chars.next()? {
                'n' => out.push('\n'),
                't' => out.push('\t'),
                'r' => out.push('\r'),
                'b' => out.push('\u{8}'),
                'f' => out.push('\u{c}'),
                'u' => {
                    let hex: String = chars.by_ref().take(4).collect();
                    let unit = u32::from_str_radix(&hex, 16).ok()?;
                    out.push(decode_unit(unit, &mut chars)?);
                }
                other => out.push(other),
            },
            other => out.push(other),
        }
    }
    None
}

/// A UTF-16 unit from a `\u` escape; a high surrogate takes the following low one.
fn decode_unit(unit: u32, chars: &mut std::str::Chars<'_>) -> Option<char> {
    if !(0xD800..0xDC00).contains(&unit) {
        return char::from_u32(unit);
    }
    let rest = chars.as_str();
    let low = rest.strip_prefix("\\u")?.get(..4)?;
    let low = u32::from_str_radix(low, 16).ok()?;
    for _ in 0..6 {
        chars.next();
    }
    char::from_u32(0x10000 + ((unit - 0xD800) << 10) + (low - 0xDC00))
}

pub fn read_tables(run_folder: &Path) -> Result<Tables, String> {
    let lines = run_lines(run_folder)?;
    let mut tables = Tables {
        locations: BodyLocations::default(),
        defaults: DefaultClothing::default(),
        restrictions: Vec::new(),
        rows: Vec::new(),
        common_colours: Vec::new(),
    };
    let mut exclusions: Vec<(String, Vec<String>)> = Vec::new();
    for line in &lines {
        let Some((key, value)) = line.split_once(" :: ") else {
            continue;
        };
        let words: Vec<&str> = key.split(' ').collect();
        match words.as_slice() {
            ["location", _, id] => tables
                .locations
                .add_location(id, value.contains("multi=true")),
            ["exclusive", id] => exclusions.push((
                (*id).to_owned(),
                value
                    .split(',')
                    .filter(|s| !s.is_empty())
                    .map(str::to_owned)
                    .collect(),
            )),
            ["default", garment, form] => set_default(&mut tables.defaults, garment, form, value),
            ["haircutDefinition", _] => tables.restrictions.push(restriction_of(value)),
            ["haircutOutfitDefinition", _] => tables.rows.push(row_of(value)),
            ["common", "colours"] => tables.common_colours = colours_of(value),
            _ => {}
        }
    }
    for (id, others) in exclusions {
        for other in others {
            tables.locations.set_exclusive(&id, &other);
        }
    }
    Ok(tables)
}

fn set_default(defaults: &mut DefaultClothing, garment: &str, form: &str, value: &str) {
    let names: Vec<String> = match value.split_once(' ') {
        Some((_, list)) => list.split('|').map(str::to_owned).collect(),
        None => Vec::new(),
    };
    let target: &mut GarmentForms = match garment {
        "Pants" => &mut defaults.pants,
        "TShirt" => &mut defaults.tshirt,
        "TShirtDecal" => &mut defaults.tshirt_decal,
        "Vest" => &mut defaults.vest,
        _ => return,
    };
    match form {
        "hue" => target.hue = names,
        "texture" => target.texture = names,
        "tint" => target.tint = names,
        _ => {}
    }
}

/// `key=value` cells separated by tabs.
fn cells_of(value: &str) -> impl Iterator<Item = (&str, &str)> {
    value.split('\t').filter_map(|cell| cell.split_once('='))
}

fn restriction_of(value: &str) -> HaircutRestriction {
    let (mut name, mut only_for, mut age) = (String::new(), String::new(), 0.0);
    for (key, text) in cells_of(value) {
        match key {
            "name" => name = text.to_owned(),
            "onlyFor" => only_for = text.to_owned(),
            "minWorldAge" => age = text.parse().unwrap_or(0.0),
            _ => {}
        }
    }
    HaircutRestriction::new(&name, &only_for, age)
}

fn row_of(value: &str) -> OutfitHairRow {
    let mut row = OutfitHairRow::default();
    for (key, text) in cells_of(value) {
        let owned = text.to_owned();
        let text = Some(owned.clone());
        match key {
            "outfit" => row.outfit = owned,
            "haircut" => row.haircut = text,
            "femaleHaircut" => row.female_haircut = text,
            "maleHaircut" => row.male_haircut = text,
            "beard" => row.beard = text,
            "haircutColor" => row.haircut_colour = text,
            _ => {}
        }
    }
    row
}

/// `20 ImmutableColor (r,g,b,a) ImmutableColor (...)`.
fn colours_of(value: &str) -> Vec<HairColour> {
    value
        .split("ImmutableColor (")
        .skip(1)
        .filter_map(|part| {
            let inside = part.split(')').next()?;
            let numbers: Vec<f32> = inside
                .split(',')
                .filter_map(|n| n.trim().parse().ok())
                .collect();
            let [red, green, blue, alpha] = <[f32; 4]>::try_from(numbers).ok()?;
            Some(HairColour {
                red,
                green,
                blue,
                alpha,
            })
        })
        .collect()
}
