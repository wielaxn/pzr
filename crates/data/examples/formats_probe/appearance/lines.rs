//! The lines the oracle's `full_dump` probe printed: everything Lua can read about the appearance data, in the
//! same text form (`<key> :: <value>`), so the harness compares them one by one.

use pz_data::appearance::clothing_item::ClothingItemAsset;
use pz_data::appearance::hair::{HairStyle, Sex};
use pz_data::appearance::sorted_names::{
    BEARD_TEXT_PREFIX, HAIR_TEXT_PREFIX, VOICE_TEXT_PREFIX, names_sorted_by_text,
};

use super::world::World;

/// The hat categories the oracle asked every hair style about.
const CATEGORIES: [&str; 12] = [
    "default",
    "Group01",
    "Group02",
    "Group03",
    "Group04",
    "Group05",
    "Group06",
    "Group07",
    "nohair",
    "nohairnobeard",
    "nobeard",
    "zzNone",
];
/// The names the oracle looked up in every list.
const FIND_NAMES: [&str; 12] = [
    "",
    "bald",
    "BALD",
    "Picard",
    "picard",
    "PICARD",
    "nonexistent",
    "zzhairm1",
    "ZZHAIRM1",
    "zzhairdup",
    "bob",
    "BOB",
];
const FIND_BLANK: &str = " ";
const FIND_PREFIXES: [&str; 8] = [
    "VoiceMale",
    "voicemale",
    "VOICEFEMALE",
    "ZzVoice",
    "zzvoice",
    "ZZVOICE",
    "ZzVoiceOther",
    "",
];
const HAT_CATEGORIES: [&str; 11] = [
    "default",
    "Group01",
    "group01",
    "GROUP02",
    "Group03",
    "nohair",
    "NoHair",
    "nohairnobeard",
    "NOHAIRNOBEARD",
    "nobeard",
    "zz",
];
const MALE_HAT_STYLE: &str = "Recede";
const FEMALE_HAT_STYLE: &str = "Spike";

pub fn dump_lines(world: &World) -> Vec<String> {
    let mut out = Vec::new();
    let data = &world.data;
    let text_of = |key: &str| world.text_of(key);
    out.push(format!(
        "outfits female :: {}",
        data.outfits.sorted_names(true).join("|")
    ));
    out.push(format!(
        "outfits male :: {}",
        data.outfits.sorted_names(false).join("|")
    ));
    for (label, sex) in [("female", Sex::Female), ("male", Sex::Male)] {
        let names: Vec<String> = data.hair.list(sex).iter().map(|s| s.name.clone()).collect();
        let sorted = names_sorted_by_text(&names, HAIR_TEXT_PREFIX, &text_of);
        out.push(format!("hairsorted {label} :: {}", sorted.join("|")));
    }
    let beard_names: Vec<String> = data
        .beards
        .styles()
        .iter()
        .map(|s| s.name.clone())
        .collect();
    out.push(format!(
        "beardsorted all :: {}",
        names_sorted_by_text(&beard_names, BEARD_TEXT_PREFIX, &text_of).join("|")
    ));
    for (label, sex) in [("female", Sex::Female), ("male", Sex::Male)] {
        for (index, style) in data.hair.list(sex).iter().enumerate() {
            out.push(format!(
                "hair {label} {index} {} :: {}",
                style.name,
                hair_value(style)
            ));
        }
    }
    for (index, style) in data.beards.styles().iter().enumerate() {
        out.push(format!(
            "beard {index} {} :: level={} trim={} valid={}",
            style.name,
            style.level,
            style.trim_choices.join("|"),
            style.is_valid()
        ));
    }
    for (index, style) in data.voices.styles().iter().enumerate() {
        out.push(format!(
            "voice {index} {} :: prefix={} type={} body={} valid={}",
            style.name,
            style.prefix,
            style.voice_type,
            style.body_type_default,
            style.is_valid()
        ));
    }
    let voice_names: Vec<String> = data
        .voices
        .styles()
        .iter()
        .map(|s| s.name.clone())
        .filter(|n| !n.is_empty())
        .collect();
    out.push(format!(
        "voicesorted all :: {}",
        names_sorted_by_text(&voice_names, VOICE_TEXT_PREFIX, &text_of).join("|")
    ));
    out.push(format!(
        "text Hair_Bald :: {} Beard_Full={} Voice_Kate={}",
        text_of("IGUI_Hair_Bald"),
        text_of("IGUI_Beard_Full"),
        text_of("IGUI_Voice_Kate")
    ));
    out.extend(clothing_lines(world));
    out.extend(find_lines(world));
    out.push("done".to_owned());
    out
}

fn hair_value(style: &HairStyle) -> String {
    let alternates: Vec<String> = CATEGORIES
        .iter()
        .map(|c| format!("{c}>{}", style.alternate(c)))
        .collect();
    format!(
        "level={} trim={} attached={} grow={} nochoose={} valid={} alts={}",
        style.level,
        style.trim_choices.join("|"),
        style.attached_hair,
        style.grow_reference,
        style.no_choose,
        style.is_valid(),
        alternates.join(",")
    )
}

fn nil_or(text: &Option<String>) -> &str {
    text.as_deref().unwrap_or("nil")
}

fn clothing_lines(world: &World) -> Vec<String> {
    let mut lines = Vec::new();
    let mut count = 0;
    for item in world.loaded.items.catalog.all() {
        let Some(asset) = item
            .clothing_item()
            .and_then(|c| world.data.asset_of_clothing_item(c))
        else {
            continue;
        };
        count += 1;
        let full = item.full_type();
        lines.push(format!(
            "cloth {full} :: {}",
            cloth_value(&full, item.clothing_item().unwrap_or(""), asset)
        ));
    }
    lines.push(format!("cloth count :: {count}"));
    for item in world.loaded.items.catalog.all() {
        let Some(asset) = item
            .clothing_item()
            .and_then(|c| world.data.asset_of_clothing_item(c))
        else {
            continue;
        };
        if let Some(group) = &asset.decal_group {
            let list = world.data.decal_names_for(asset).join("|");
            lines.push(format!(
                "decals {} :: group={group} list={list}",
                item.full_type()
            ));
        }
    }
    lines
}

fn cloth_value(full: &str, clothing_item: &str, asset: &ClothingItemAsset) -> String {
    format!(
        "script={full} item={clothing_item} asset={} male={} female={} altmale={} altfemale={} hasModel={} base={} choices={} spawn={} hue={} tint={} decal={} hat={} mask={} empty=false ready={}",
        asset.display_text(),
        nil_or(&asset.male_model),
        nil_or(&asset.female_model),
        nil_or(&asset.alt_male_model),
        nil_or(&asset.alt_female_model),
        asset.has_model(),
        asset.base_textures.join("|"),
        asset.texture_choices.join("|"),
        asset.spawn_with.join("|"),
        asset.allow_random_hue,
        asset.allow_random_tint,
        nil_or(&asset.decal_group),
        asset.is_hat(),
        asset.is_mask(),
        asset.is_ready()
    )
}

fn find_lines(world: &World) -> Vec<String> {
    let data = &world.data;
    let mut lines = Vec::new();
    let name_of = |style: Option<&str>| style.unwrap_or("nil").to_owned();
    let queries = FIND_NAMES.iter().chain(std::iter::once(&FIND_BLANK));
    for query in queries {
        lines.push(format!(
            "find male [{query}] :: {}  female :: {}  beard :: {}  voice :: {}",
            name_of(data.hair.find(Sex::Male, query).map(|s| s.name.as_str())),
            name_of(data.hair.find(Sex::Female, query).map(|s| s.name.as_str())),
            name_of(data.beards.find(query).map(|s| s.name.as_str())),
            name_of(data.voices.find(query).map(|s| s.name.as_str())),
        ));
    }
    for prefix in FIND_PREFIXES {
        let found = data
            .voices
            .find(prefix)
            .map(|v| format!("{}/{}", v.name, v.voice_type));
        lines.push(format!(
            "find voice prefix [{prefix}] :: {}",
            found.unwrap_or_else(|| "nil".to_owned())
        ));
    }
    for (label, sex, style_name) in [
        ("male", Sex::Male, MALE_HAT_STYLE),
        ("female", Sex::Female, FEMALE_HAT_STYLE),
    ] {
        let style = data.hair.find(sex, style_name);
        for category in HAT_CATEGORIES {
            let result = style
                .and_then(|s| data.hair.alternate_for_hat(s, category))
                .map(|s| s.name.as_str());
            let shown = style.map_or("nil", |s| s.name.as_str());
            lines.push(format!(
                "altforhat {label} {shown} [{category}] :: {}",
                name_of(result)
            ));
        }
    }
    lines
}
