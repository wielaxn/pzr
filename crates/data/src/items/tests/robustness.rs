//! The reader never panics on any input, and reads back what a generated script says.
//!
//! Random inputs come from the project's own seeded generator, so a failure is reproducible from the printed
//! seed.

use pz_core::WorldRng;

use super::{file, load};
use crate::items::{ItemReader, PropertyValue};

/// Characters that matter to the grammar, drawn more often than other bytes.
const SYNTAX_ALPHABET: &[u8] = b"{}{},,,===;;:/**/ \t\n\r\"'.-+0123456789eEpxXfFabcmodulitemcomponentWeightTagsIcon\xef\xbb\xbf";

fn random_script(rng: &mut WorldRng, length: usize) -> String {
    let bytes: Vec<u8> = (0..length)
        .map(|_| {
            if rng.chance(0.9) {
                SYNTAX_ALPHABET[rng.below(SYNTAX_ALPHABET.len() as u64) as usize]
            } else {
                rng.next_u32() as u8
            }
        })
        .collect();
    String::from_utf8_lossy(&bytes).into_owned()
}

fn read_everything(text: &str) {
    let mut reader = ItemReader::default();
    reader.read_file(&file("pz-vanilla", "fuzz.txt"), text);
    let loaded = reader.finish();
    for item in loaded.catalog.all() {
        for (id, _) in crate::items::all_item_keys() {
            let _ = item.property(id);
        }
    }
}

#[test]
fn random_bytes_never_panic() {
    for seed in 0..3000 {
        let mut rng = WorldRng::from_seed(seed);
        let length = rng.below(400) as usize;
        let text = random_script(&mut rng, length);
        let result = std::panic::catch_unwind(|| read_everything(&text));
        assert!(result.is_ok(), "panic for seed {seed}: {text:?}");
    }
}

#[test]
fn every_truncation_of_a_valid_script_is_read_without_panic() {
    let script = "module T {\n /* c */ item A {\n Weight = 1.5, Tags = a;b, ItemType = food,\n \
                  component FluidContainer { Capacity = 2, Fluids { fluid = W:1, } }\n ColorRed = 9, } \
                  item B { Tooltip = x=y, Icon = I, } }\n";
    for end in 0..=script.len() {
        if script.is_char_boundary(end) {
            read_everything(&script[..end]);
        }
    }
}

/// A random item written in random but valid style, and the values it should load with.
struct GeneratedItem {
    name: String,
    weight: f32,
    count: i32,
    cosmetic: bool,
    tooltip: String,
}

fn generated_item(rng: &mut WorldRng, index: usize) -> GeneratedItem {
    GeneratedItem {
        name: format!("Gen{index}"),
        weight: (rng.unit_f64() * 1000.0 - 100.0) as f32,
        count: rng.int_in_range(-5000, 5000).unwrap_or(0) as i32,
        cosmetic: rng.chance(0.5),
        tooltip: format!("tip {}", rng.below(1_000_000)),
    }
}

fn written_item(rng: &mut WorldRng, item: &GeneratedItem) -> String {
    let gap = |rng: &mut WorldRng| [" ", "\n  ", "\t", " /* note */ ", ""][rng.below(5) as usize];
    let key_case = |rng: &mut WorldRng, key: &str| match rng.below(3) {
        0 => key.to_lowercase(),
        1 => key.to_uppercase(),
        _ => key.to_owned(),
    };
    let entries = [
        format!(
            "{}{}={}{}",
            key_case(rng, "Weight"),
            gap(rng),
            gap(rng),
            item.weight
        ),
        format!("{} = {}", key_case(rng, "Count"), item.count),
        format!(
            "{} = {}",
            key_case(rng, "Cosmetic"),
            if item.cosmetic { "TRUE" } else { "no" }
        ),
        format!("{}={}{}", key_case(rng, "Tooltip"), gap(rng), item.tooltip),
    ];
    let body: Vec<String> = entries.iter().map(|e| format!("{}{e}", gap(rng))).collect();
    format!(
        "item {}{}{{{},{}}}",
        item.name,
        gap(rng),
        body.join(","),
        gap(rng)
    )
}

#[test]
fn generated_items_load_with_the_values_they_were_written_with() {
    for seed in 0..200 {
        let mut rng = WorldRng::from_seed(seed);
        let items: Vec<GeneratedItem> = (0..8).map(|i| generated_item(&mut rng, i)).collect();
        let blocks: Vec<String> = items
            .iter()
            .map(|item| written_item(&mut rng, item))
            .collect();
        let script = format!("module G {{\n{}\n}}", blocks.join("\n"));
        let loaded = load(&[("gen.txt", &script)]);
        assert_eq!(loaded.catalog.len(), items.len(), "seed {seed}:\n{script}");
        for item in &items {
            let got = loaded.catalog.get(&format!("G.{}", item.name)).unwrap();
            let expected_weight = f64::from(item.weight.max(0.0));
            assert_eq!(
                got.property_of_key("Weight"),
                Some(PropertyValue::Number(expected_weight)),
                "seed {seed}"
            );
            assert_eq!(
                got.property_of_key("Count"),
                Some(PropertyValue::Integer(item.count))
            );
            assert_eq!(
                got.property_of_key("Cosmetic"),
                Some(PropertyValue::Boolean(item.cosmetic))
            );
            assert_eq!(
                got.property_of_key("Tooltip"),
                Some(PropertyValue::Text(item.tooltip.as_str().into()))
            );
        }
    }
}

/// Words of the recipe and fluid grammars, so random scripts reach those readers too.
const RECIPE_WORDS: [&str; 16] = [
    "module Base {",
    "craftRecipe R {",
    "fluid F {",
    "energy E {",
    "entity N { component CraftRecipe {",
    "inputs {",
    "outputs {",
    "item 1 [A;B]",
    "fluid 1.0 [Water]",
    "-fluid",
    "+item",
    "mapper:m",
    "itemMapper m {",
    "tags[x;y]",
    "Categories { Water,",
    "}",
];

#[test]
fn random_recipe_and_fluid_scripts_never_panic() {
    for seed in 0..1500 {
        let mut rng = WorldRng::from_seed(seed);
        let mut text = String::new();
        for _ in 0..rng.below(40) {
            if rng.chance(0.7) {
                text.push_str(RECIPE_WORDS[rng.below(RECIPE_WORDS.len() as u64) as usize]);
            } else {
                text.push_str(&random_script(&mut rng, 6));
            }
            text.push_str([" ", ", ", "\n"][rng.below(3) as usize]);
        }
        let result = std::panic::catch_unwind(|| {
            let mut loaded = crate::test_support::load(&[("r.txt", &text)]);
            let order: Vec<String> = loaded
                .items
                .catalog
                .all()
                .iter()
                .map(|i| i.full_type())
                .collect();
            loaded.read_recipe_values_in_order(&order);
            let context = loaded.line_context();
            for recipe in loaded
                .recipes
                .craft_recipes
                .iter()
                .chain(&loaded.recipes.entity_recipes)
            {
                for line in &recipe.inputs {
                    let _ = (
                        context.possible_input_items(line),
                        context.possible_input_fluids(line),
                    );
                }
            }
        });
        assert!(result.is_ok(), "panic for seed {seed}: {text:?}");
    }
}
