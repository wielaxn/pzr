//! Which radio files are read, in what order, and how their channels are registered under frequencies.
//! spec: data.radio.data.001 F2, F3, H1, H3, R1.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use pz_core::WorldRng;

use crate::translations::json::hash_map_order;

use super::reader::{LineText, SetupError, read_radio_file};
use super::types::{AdvertSegment, RadioChannel, RadioFile, SegmentPlace};

/// A file is read when its full path, lowercased, contains this text (F2).
const FILE_PATH_MARK: &str = "xml";
/// The folder below `common` or the version folder that holds radio files.
const RADIO_FOLDER: &str = "media/radio";
/// Of 101 equally likely values, this many give a broadcast an advert segment (R1).
const ADVERT_DRAW_SIZE: u64 = 101;
const ADVERT_GIVEN_BELOW: u64 = 75;
/// Of 101 equally likely values, this many place the segment before the broadcast (R1).
const SEGMENT_BEFORE_BELOW: u64 = 50;

/// F2: the radio files below a folder that holds `media/radio`, as `(lowercased path relative to that folder, path)`,
/// sorted.
pub fn radio_files_below(base: &Path) -> Vec<(String, PathBuf)> {
    let mut found = Vec::new();
    collect(base, &base.join(RADIO_FOLDER), &mut found);
    found.sort();
    found
}

fn collect(root: &Path, folder: &Path, found: &mut Vec<(String, PathBuf)>) {
    let Ok(entries) = std::fs::read_dir(folder) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect(root, &path, found);
        } else if path
            .to_string_lossy()
            .to_lowercase()
            .contains(FILE_PATH_MARK)
        {
            let relative = path.strip_prefix(root).unwrap_or(&path);
            let key = relative.to_string_lossy().replace('\\', "/").to_lowercase();
            found.push((key, path));
        }
    }
}

/// F3: a mod's files: the `common` and version folder files merged by relative path (`common` wins), in the order
/// of a Java hash map of the lowercased relative paths.
pub fn mod_radio_files(common: &Path, version: &Path) -> Vec<PathBuf> {
    let mut seen = HashSet::new();
    let mut merged: Vec<(String, PathBuf)> = Vec::new();
    for (relative, path) in radio_files_below(common)
        .into_iter()
        .chain(radio_files_below(version))
    {
        if seen.insert(relative.clone()) {
            merged.push((relative, path));
        }
    }
    hash_map_order(merged)
        .into_iter()
        .map(|(_, path)| path)
        .collect()
}

/// One file to read: its text and whether it is the game's own.
pub struct RadioSource {
    pub text: String,
    pub vanilla: bool,
}

/// What the radio set-up produced.
#[derive(Debug, Clone, Default)]
pub struct RadioWorld {
    /// The registered channels in registration order (H1).
    pub channels: Vec<RadioChannel>,
}

/// Reads every source in order and registers the channels. A setup error anywhere leaves the world empty (G11).
pub fn build_radio_world(
    sources: &[RadioSource],
    line_text: LineText<'_>,
    rng: &mut WorldRng,
) -> Result<RadioWorld, SetupError> {
    let mut files: Vec<(RadioFile, bool)> = Vec::new();
    // Files are built last to first, so the first error found is the last file's; any error ends the set-up.
    for source in sources.iter().rev() {
        if let Ok(file) = read_radio_file(&source.text, line_text)? {
            files.push((file, source.vanilla));
        }
    }
    files.reverse();
    let mut world = RadioWorld::default();
    for (mut file, vanilla) in files {
        draw_advert_segments(&mut file, rng);
        for mut channel in std::mem::take(&mut file.channels) {
            channel.vanilla = vanilla;
            activate_start_script(&mut channel, rng);
            world.register(channel);
        }
    }
    Ok(world)
}

impl RadioWorld {
    /// H1: a taken frequency drops the new channel unless it replaces a game channel with a mod's.
    fn register(&mut self, channel: RadioChannel) {
        match self
            .channels
            .iter()
            .position(|c| c.frequency == channel.frequency)
        {
            None => self.channels.push(channel),
            Some(at) if self.channels[at].vanilla && !channel.vanilla => {
                self.channels[at] = channel
            }
            Some(_) => {}
        }
    }

    /// The channel registered under a frequency.
    pub fn channel(&self, frequency: i32) -> Option<&RadioChannel> {
        self.channels.iter().find(|c| c.frequency == frequency)
    }
}

/// H3: the channel's loop is 1 and its maximum is drawn from `loopmin` up to `loopmax - 1` (or `loopmin`).
fn activate_start_script(channel: &mut RadioChannel, rng: &mut WorldRng) {
    let Some(script) = channel.script(&channel.start_script) else {
        return;
    };
    let (low, high) = (script.loop_min, script.loop_max);
    channel.current_script = Some(script.name.clone());
    channel.current_loop = 1;
    channel.max_loops = if low < high {
        rng.int_in_range(i64::from(low), i64::from(high) - 1)
            .map_or(low, |v| v as i32)
    } else {
        low
    };
}

/// R1: each broadcast that links to an advert script of its file draws whether it gets a segment, and where.
fn draw_advert_segments(file: &mut RadioFile, rng: &mut WorldRng) {
    let adverts = file.adverts.clone();
    for channel in &mut file.channels {
        for script in &mut channel.scripts {
            for broadcast in &mut script.broadcasts {
                let Some(advert) = broadcast
                    .advert_script
                    .as_ref()
                    .and_then(|id| adverts.iter().find(|a| &a.guid == id))
                else {
                    continue;
                };
                if advert.broadcasts.is_empty() || rng.below(ADVERT_DRAW_SIZE) >= ADVERT_GIVEN_BELOW
                {
                    continue;
                }
                let place = if rng.below(ADVERT_DRAW_SIZE) < SEGMENT_BEFORE_BELOW {
                    SegmentPlace::Before
                } else {
                    SegmentPlace::After
                };
                let advert_broadcast = rng.below(advert.broadcasts.len() as u64) as usize;
                broadcast.segment = Some(AdvertSegment {
                    place,
                    advert_broadcast,
                });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn source(freq: i32, name: &str, vanilla: bool) -> RadioSource {
        RadioSource {
            text: format!(
                "<RadioData><RootInfo><FileGUID>g</FileGUID></RootInfo><Channels><ChannelEntry ID=\"{name}\" name=\"{name}\" cat=\"Radio\" freq=\"{freq}\" startscript=\"main\">\
                 <ScriptEntry ID=\"s\" name=\"main\" loopmin=\"1\" loopmax=\"4\"/></ChannelEntry></Channels></RadioData>"
            ),
            vanilla,
        }
    }

    fn names(world: &RadioWorld) -> Vec<&str> {
        world.channels.iter().map(|c| c.name.as_str()).collect()
    }

    #[test]
    fn a_mod_replaces_a_game_channel_in_place_but_mods_do_not_replace_each_other() {
        let sources = [
            source(1, "game1", true),
            source(2, "game2", true),
            source(1, "mod1", false),
            source(1, "mod2", false),
            source(3, "mod3", false),
            source(3, "mod4", false),
        ];
        let world =
            build_radio_world(&sources, &|id| id.to_owned(), &mut WorldRng::from_seed(1)).unwrap();
        assert_eq!(names(&world), ["mod1", "game2", "mod3"]);
    }

    #[test]
    fn loop_counts_follow_the_exclusive_upper_bound() {
        let mut seen = [0u32; 6];
        let mut rng = WorldRng::from_seed(5);
        for _ in 0..600 {
            let world =
                build_radio_world(&[source(1, "a", true)], &|id| id.to_owned(), &mut rng).unwrap();
            seen[world.channels[0].max_loops as usize] += 1;
        }
        assert_eq!(seen[0] + seen[4] + seen[5], 0);
        assert!(seen[1] > 100 && seen[2] > 100 && seen[3] > 100);
    }

    #[test]
    fn one_bad_file_empties_the_set_up() {
        let bad = RadioSource {
            text: "<RadioData><RootInfo><FileGUID>g</FileGUID></RootInfo><Channels><ChannelEntry ID=\"c\" name=\"n\" cat=\"nope\" freq=\"1\" startscript=\"m\"/></Channels></RadioData>".to_owned(),
            vanilla: false,
        };
        let sources = [source(1, "good", true), bad];
        assert!(
            build_radio_world(&sources, &|id| id.to_owned(), &mut WorldRng::from_seed(1)).is_err()
        );
    }
}
