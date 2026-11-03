//! Sound and sound category lines (spec sounds.md S10, V1, V2; README `sound`, `sound_category`).

use std::collections::HashSet;

use pz_data::LoadedScripts;
use pz_data::sound_scripts::{SoundClip, SoundScript};

use crate::dump::{flag, number, text};
use crate::json;

use super::{Props, identity_props, line, prop, seven_decimals};

const SOUND_KIND: &str = "sound";
const CATEGORY_KIND: &str = "sound_category";
const OBJECT_TYPE: &str = "Sound";
/// How the dump writes an unset event, file or distance.
const NO_NAME: &str = "nil";
const NO_DISTANCE: &str = "-";
/// V2: the user's sound settings change nothing in the scripts, so a sound's user volume is 1.
const DEFAULT_USER_VOLUME: f64 = 1.0;

pub fn lines(loaded: &LoadedScripts) -> Vec<String> {
    let catalog = &loaded.sounds;
    let in_table: HashSet<&str> = catalog.table().map(|s| s.identity.name.as_str()).collect();
    let mut lines: Vec<String> = catalog
        .sounds
        .iter()
        .enumerate()
        .map(|(order, sound)| {
            let known = in_table.contains(sound.identity.name.as_str());
            let props = identity_props(&sound.identity, OBJECT_TYPE);
            line(
                SOUND_KIND,
                &sound.identity.name,
                order,
                props,
                extra(sound, known),
            )
        })
        .collect();
    for (order, category) in catalog.categories().into_iter().enumerate() {
        let names: Vec<String> = catalog
            .sounds_in_category(category)
            .into_iter()
            .map(json::string)
            .collect();
        let props = vec![prop("getName", text(category))];
        let extra = vec![prop("sounds", json::array(&names))];
        lines.push(line(CATEGORY_KIND, category, order, props, extra));
    }
    lines
}

fn extra(sound: &SoundScript, known: bool) -> Props {
    let mut extra = vec![prop("known", flag(known))];
    if known {
        extra.push(prop("clips", clip_texts(sound)));
        extra.push(prop("gameSound", game_sound(sound)));
    }
    extra
}

/// The distinct clips, sorted.
fn clip_texts(sound: &SoundScript) -> String {
    let mut texts: Vec<String> = sound.clips.iter().map(clip_text).collect();
    texts.sort();
    texts.dedup();
    let encoded: Vec<String> = texts.iter().map(|t| json::string(t)).collect();
    json::array(&encoded)
}

/// `<event or nil>|<file or nil>|<volume>|<pitch>|<min or ->|<max or ->|<stop immediate>`.
fn clip_text(clip: &SoundClip) -> String {
    let distance = |d: Option<i32>| d.map_or(NO_DISTANCE.to_owned(), |d| seven_decimals(d as f32));
    format!(
        "{}|{}|{}|{}|{}|{}|{}",
        clip.event.as_deref().unwrap_or(NO_NAME),
        clip.file.as_deref().unwrap_or(NO_NAME),
        seven_decimals(clip.volume),
        seven_decimals(clip.pitch),
        distance(clip.distance_min),
        distance(clip.distance_max),
        clip.stop_immediate
    )
}

fn game_sound(sound: &SoundScript) -> String {
    let mut getters: Props = vec![
        prop("getCategory", text(&sound.category)),
        prop("getMasterName", text(&sound.master)),
        prop(
            "getMaxDistanceOfClips",
            number(f64::from(sound.max_distance_of_clips())),
        ),
        prop("getName", text(&sound.identity.name)),
        prop("getUserVolume", number(DEFAULT_USER_VOLUME)),
        prop("isLooped", flag(sound.looped)),
    ];
    getters.sort();
    json::object(&getters)
}
