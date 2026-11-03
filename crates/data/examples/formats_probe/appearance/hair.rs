//! Random hair, beard and hair colour for an outfit (the oracle's `hair` probe, as histograms). The probe adds the
//! same rows to the tables that the oracle's probe added to the game's Lua tables.

use std::collections::BTreeMap;

use pz_core::rng::WorldRng;
use pz_data::appearance::hair::Sex;
use pz_data::appearance::hair_choice::{
    HairChooser, HairColour, HairOutfitDefinitions, HaircutRestriction, OutfitHairRow,
};

use super::tables::Tables;
use super::world::World;
use crate::{dump, json};

const SEED_BASE: u64 = 0x4a1b_5eed_0000_0002;
/// How the oracle's probe shows the empty name.
const EMPTY_NAME_KEY: &str = "<empty>";

fn row(outfit: &str, fields: &[(&str, &str)]) -> OutfitHairRow {
    let mut row = OutfitHairRow {
        outfit: outfit.to_owned(),
        ..OutfitHairRow::default()
    };
    for (key, text) in fields {
        let text = Some((*text).to_owned());
        match *key {
            "haircut" => row.haircut = text,
            "femaleHaircut" => row.female_haircut = text,
            "maleHaircut" => row.male_haircut = text,
            "beard" => row.beard = text,
            _ => row.haircut_colour = text,
        }
    }
    row
}

/// The tables with the rows the oracle's probe inserted after the game's own.
fn definitions_with_probe_rows(tables: &Tables) -> HairOutfitDefinitions {
    let mut restrictions = tables.restrictions.clone();
    restrictions.push(HaircutRestriction::new("Messy", "ZzO_HairA", 0.0));
    restrictions.push(HaircutRestriction::new(
        "Short",
        "ZzO_HairA,ZzO_HairB",
        100_000.0,
    ));
    let mut rows = tables.rows.clone();
    rows.extend([
        row("ZzO_HairA", &[("haircut", "CrewCut:20;Picard:10")]),
        row(
            "ZzO_HairB",
            &[
                ("femaleHaircut", "Long:30;null:10"),
                ("maleHaircut", "Recede:25;random:15"),
                ("beard", "Full:30;null:20"),
            ],
        ),
        row(
            "ZzO_HairC",
            &[("haircut", "MohawkFan:100"), ("beard", "Goatee:100")],
        ),
        row(
            "ZzO_HairE",
            &[
                ("haircut", "Recede:70;Short:50"),
                ("haircutColor", "0.1,0.2,0.3:40"),
            ],
        ),
        row("ZzO_Hair", &[("haircutColor", "0.1,0.2,0.3:40")]),
        row(
            "ZzO_HairF",
            &[("haircut", "null:100"), ("beard", "null:100")],
        ),
        row(
            "ZzO_HairG",
            &[("haircut", "Recede:30"), ("femaleHaircut", "Long:50")],
        ),
        row("zzo_hairH", &[("haircut", "Recede:100")]),
        row("ZzO_HairI", &[("haircut", "Recede:100")]),
        row("ZzO_HairI", &[("haircut", "Short:100")]),
    ]);
    HairOutfitDefinitions::new(restrictions, &rows).0
}

fn shown(name: &str) -> String {
    if name.is_empty() {
        EMPTY_NAME_KEY.to_owned()
    } else {
        name.to_owned()
    }
}

fn histogram(draws: usize, mut draw: impl FnMut() -> String) -> String {
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    for _ in 0..draws {
        *counts.entry(shown(&draw())).or_default() += 1;
    }
    let fields: Vec<(String, String)> = counts
        .into_iter()
        .map(|(k, v)| (k, v.to_string()))
        .collect();
    json::object(&fields)
}

fn names_array(names: &[String]) -> String {
    json::array(&names.iter().map(|n| json::string(n)).collect::<Vec<_>>())
}

pub fn colour_text(colour: &HairColour) -> String {
    format!(
        "ImmutableColor ({},{},{},{})",
        dump::float_text(colour.red),
        dump::float_text(colour.green),
        dump::float_text(colour.blue),
        dump::float_text(colour.alpha)
    )
}

pub fn draws(
    world: &World,
    tables: &Tables,
    seed: u64,
    case_id: &str,
    outfit: &str,
    times: usize,
) -> String {
    let definitions = definitions_with_probe_rows(tables);
    let chooser = HairChooser {
        hair: &world.data.hair,
        beards: &world.data.beards,
        definitions: &definitions,
        common_colours: &tables.common_colours,
        world_age_days: 0.0,
    };
    let valid = |sex| -> Vec<String> {
        chooser
            .valid_styles(sex, outfit)
            .iter()
            .map(|s| s.name.clone())
            .collect()
    };
    let mut rng = WorldRng::from_seed(
        SEED_BASE
            ^ case_id
                .bytes()
                .map(u64::from)
                .sum::<u64>()
                .wrapping_mul(0x9e37_79b9)
            ^ seed.wrapping_mul(0x9e37_79b9_7f4a_7c15),
    );
    let male = histogram(times, || {
        chooser.random_hair_style(Sex::Male, outfit, &mut rng)
    });
    let female = histogram(times, || {
        chooser.random_hair_style(Sex::Female, outfit, &mut rng)
    });
    let beard = histogram(times, || chooser.random_beard(outfit, &mut rng));
    json::object(&[
        ("case".to_owned(), json::string(case_id)),
        ("kind".to_owned(), json::string("hair")),
        ("outfit".to_owned(), json::string(outfit)),
        ("n".to_owned(), times.to_string()),
        ("valid_male".to_owned(), names_array(&valid(Sex::Male))),
        ("valid_female".to_owned(), names_array(&valid(Sex::Female))),
        ("male".to_owned(), male),
        ("female".to_owned(), female),
        ("beard".to_owned(), beard),
    ])
}

/// The hair colour a man dressed in the outfit and synched gets, `times` times.
pub fn colours(
    world: &World,
    tables: &Tables,
    seed: u64,
    case_id: &str,
    outfit: &str,
    times: usize,
) -> String {
    let definitions = definitions_with_probe_rows(tables);
    let chooser = HairChooser {
        hair: &world.data.hair,
        beards: &world.data.beards,
        definitions: &definitions,
        common_colours: &tables.common_colours,
        world_age_days: 0.0,
    };
    let mut rng = WorldRng::from_seed(
        SEED_BASE
            ^ 0x77
            ^ case_id.bytes().map(u64::from).sum::<u64>()
            ^ seed.wrapping_mul(0x9e37_79b9_7f4a_7c15),
    );
    let own_name = world
        .data
        .outfits
        .find(outfit, false)
        .map(|o| o.name.clone())
        .unwrap_or_default();
    let counts = histogram(times, || {
        let look = chooser.head_for_outfit(&own_name, false, &mut rng);
        look.hair_colour
            .as_ref()
            .map_or_else(String::new, colour_text)
    });
    json::object(&[
        ("case".to_owned(), json::string(case_id)),
        ("kind".to_owned(), json::string("colour")),
        ("outfit".to_owned(), json::string(outfit)),
        ("n".to_owned(), times.to_string()),
        ("colours".to_owned(), counts),
    ])
}
