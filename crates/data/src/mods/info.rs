//! The `mod.info` file: which key a line is and what value it gives. spec: data.mods.layout.001 I1 to I5.
//!
//! The file has no quoting and almost no trimming: each line is tested for "contains `name=`" and the like, in a fixed
//! order, so an earlier key hides a later one on the same line.

use crate::translations::json::{JsonValue, read_object};

use super::version::GAME_VERSION;

/// Web addresses a `url=` line may start with (I3).
const ALLOWED_URLS: [&str; 4] = [
    "https://steamcommunity.com",
    "https://projectzomboid.com",
    "https://theindiestone.com",
    "https://pzwiki.net",
];
const DEFAULT_ID: &str = "undefined_id";
const DEFAULT_NAME: &str = "Unnamed Mod";
/// The largest minor part of a game version bound (I3).
const MOST_MINOR: i32 = 999;
/// The valid range of a `tiledef` number (I3).
const TILE_NUMBER_RANGE: std::ops::RangeInclusive<i32> = 100..=8189;

/// A game version bound as written: `major.minor` and the text after it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VersionBound {
    pub major: i32,
    pub minor: i32,
    pub rest: String,
}

impl VersionBound {
    /// `major * 1000 + minor`, the only part that is compared.
    pub fn number(&self) -> i32 {
        self.major * 1000 + self.minor
    }

    /// The bound as Lua prints it.
    pub fn text(&self) -> String {
        format!("{}.{}{}", self.major, self.minor, self.rest)
    }
}

/// What a `mod.info` file (and the mod's `Mod.json`) says.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModInfo {
    pub id: String,
    pub name: String,
    pub description: String,
    pub author: String,
    pub mod_version: String,
    pub url: String,
    pub category: String,
    /// Stored paths relative to the mods folder's mod directory (`<folder>/<value>`).
    pub icon: String,
    pub posters: Vec<String>,
    pub require: Option<Vec<String>>,
    pub incompatible: Option<Vec<String>>,
    pub load_after: Option<Vec<String>>,
    pub load_before: Option<Vec<String>>,
    pub pack_count: usize,
    pub tile_def_count: usize,
    pub version_min: Option<VersionBound>,
    pub version_max: Option<VersionBound>,
}

impl Default for ModInfo {
    fn default() -> Self {
        ModInfo {
            id: DEFAULT_ID.to_owned(),
            name: DEFAULT_NAME.to_owned(),
            description: String::new(),
            author: String::new(),
            mod_version: String::new(),
            url: String::new(),
            category: String::new(),
            icon: String::new(),
            posters: Vec::new(),
            require: None,
            incompatible: None,
            load_after: None,
            load_before: None,
            pack_count: 0,
            tile_def_count: 0,
            version_min: None,
            version_max: None,
        }
    }
}

/// The mod cannot be used: a bad `pack`, `tiledef`, `versionMin` or `versionMax` line (I5).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvalidMod(pub String);

/// Where the picture files of `poster=` and `icon=` are looked for: the version folder first, then `common`.
pub struct PictureFolders<'a> {
    pub version_folder: &'a str,
    pub common_folder: &'a str,
    /// Whether a file exists in the version folder.
    pub exists_in_version_folder: &'a dyn Fn(&str) -> bool,
}

/// The keys in the order their tests run (I1). A key ending in `=` is tested with "contains" unless listed in
/// [`STARTS_WITH_KEYS`].
const CONTAINS_KEYS: [&str; 17] = [
    "name=",
    "poster=",
    "description=",
    "require=",
    "incompatible=",
    "loadModAfter=",
    "loadModBefore=",
    "id=",
    "author=",
    "modversion=",
    "icon=",
    "category=",
    "url=",
    "pack=",
    "tiledef=",
    "versionMax=",
    "versionMin=",
];
/// These keys must be at the start of the line.
const STARTS_WITH_KEYS: [&str; 3] = ["id=", "versionMax=", "versionMin="];

/// I1: the key a line is, and its value (the line with every occurrence of the key text removed).
fn key_of(line: &str) -> Option<(&'static str, String)> {
    let key = CONTAINS_KEYS.iter().find(|key| {
        if STARTS_WITH_KEYS.contains(key) {
            line.starts_with(**key)
        } else {
            line.contains(**key)
        }
    })?;
    Some((key, line.replace(key, "")))
}

/// Reads `mod.info` text. The mod's translation file may then replace the name and description.
pub fn read_mod_info(text: &str, pictures: &PictureFolders<'_>) -> Result<ModInfo, InvalidMod> {
    let mut info = ModInfo::default();
    for line in text.lines() {
        if let Some((key, value)) = key_of(line) {
            apply_line(&mut info, key, value, pictures)?;
        }
    }
    Ok(info)
}

fn apply_line(
    info: &mut ModInfo,
    key: &str,
    value: String,
    pictures: &PictureFolders<'_>,
) -> Result<(), InvalidMod> {
    match key {
        "name=" => {
            if has_visible_text(&value) {
                info.name = value;
            }
        }
        "poster=" => {
            if has_visible_text(&value) {
                info.posters.push(picture_path(&value, pictures));
            }
        }
        "icon=" => {
            if has_visible_text(&value) {
                info.icon = picture_path(&value, pictures);
            }
        }
        "description=" => info.description.push_str(&value),
        "require=" => info.require = Some(split_list(&value)),
        "incompatible=" => info.incompatible = Some(split_list(&value)),
        "loadModAfter=" => info.load_after = Some(split_list(&value)),
        "loadModBefore=" => info.load_before = Some(split_list(&value)),
        "id=" => {
            let id = value.trim();
            if !id.is_empty() {
                info.id = id.to_owned();
            }
        }
        "author=" => info.author = value,
        "modversion=" => info.mod_version = value,
        "category=" => info.category = value,
        "url=" => {
            if url_is_allowed(&value) {
                info.url = value;
            }
        }
        "pack=" => read_pack(info, value.trim())?,
        "tiledef=" => read_tile_def(info, value.trim())?,
        "versionMax=" => read_bound(&mut info.version_max, value.trim())?,
        "versionMin=" => read_bound(&mut info.version_min, value.trim())?,
        _ => {}
    }
    Ok(())
}

fn has_visible_text(value: &str) -> bool {
    !value.trim().is_empty()
}

fn picture_path(value: &str, folders: &PictureFolders<'_>) -> String {
    let folder = if (folders.exists_in_version_folder)(value) {
        folders.version_folder
    } else {
        folders.common_folder
    };
    format!("{folder}/{value}")
}

/// I3: every `\` removed, cut at commas; pieces kept as they are.
fn split_list(value: &str) -> Vec<String> {
    value
        .replace('\\', "")
        .split(',')
        .map(str::to_owned)
        .collect()
}

/// I3: an allowed address, or one of them followed by `/` and a path.
fn url_is_allowed(value: &str) -> bool {
    ALLOWED_URLS.iter().any(|base| {
        value == *base
            || value
                .strip_prefix(base)
                .is_some_and(|rest| rest.starts_with('/'))
    })
}

/// I3: `pack=<file> [type=ui]`.
fn read_pack(info: &mut ModInfo, value: &str) -> Result<(), InvalidMod> {
    if value.is_empty() {
        return Err(InvalidMod("empty pack".to_owned()));
    }
    if value.contains("type=") && !value.contains(' ') {
        return Err(InvalidMod("pack type without a name".to_owned()));
    }
    info.pack_count += 1;
    Ok(())
}

/// I3: `tiledef=<name> <number>` with the number from 100 to 8189.
fn read_tile_def(info: &mut ModInfo, value: &str) -> Result<(), InvalidMod> {
    let pieces: Vec<&str> = value.split_whitespace().collect();
    let [_, number] = pieces.as_slice() else {
        return Err(InvalidMod("tiledef needs a name and a number".to_owned()));
    };
    match number.parse::<i32>() {
        Ok(n) if TILE_NUMBER_RANGE.contains(&n) => {
            info.tile_def_count += 1;
            Ok(())
        }
        _ => Err(InvalidMod("tiledef number out of range".to_owned())),
    }
}

/// I3: blank is ignored; otherwise digits, a dot, digits, then anything.
fn read_bound(slot: &mut Option<VersionBound>, value: &str) -> Result<(), InvalidMod> {
    if value.is_empty() {
        return Ok(());
    }
    *slot = Some(parse_bound(value).ok_or_else(|| InvalidMod("bad game version".to_owned()))?);
    Ok(())
}

fn parse_bound(value: &str) -> Option<VersionBound> {
    let major_end = value.find(|c: char| !c.is_ascii_digit())?;
    let after_major = &value[major_end..];
    let after_dot = after_major.strip_prefix('.')?;
    let minor_end = after_dot
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(after_dot.len());
    if major_end == 0 || minor_end == 0 {
        return None;
    }
    let major: i32 = value[..major_end].parse().ok()?;
    let minor: i32 = after_dot[..minor_end].parse().ok()?;
    (minor <= MOST_MINOR).then(|| VersionBound {
        major,
        minor,
        rest: after_dot[minor_end..].to_owned(),
    })
}

impl ModInfo {
    /// A1(a): the game version is inside the mod's bounds.
    pub fn fits_game_version(&self) -> bool {
        let below_min = self
            .version_min
            .as_ref()
            .is_some_and(|b| b.number() > GAME_VERSION);
        let above_max = self
            .version_max
            .as_ref()
            .is_some_and(|b| b.number() < GAME_VERSION);
        !below_min && !above_max
    }

    /// I4: the name and description from the translation files `Mod.json`, given in the order they are read (common
    /// folder first, then the version folder; each missing key keeps the `mod.info` text; an empty text does not
    /// replace). A file that is not readable makes the mod invalid.
    pub fn apply_translation_files(&mut self, texts: &[String]) -> Result<(), InvalidMod> {
        let mut name = None;
        let mut description = None;
        for text in texts {
            let pairs = read_object(text).map_err(|e| InvalidMod(e.0))?;
            for (key, value) in pairs {
                let JsonValue::Text(value) = value else {
                    return Err(InvalidMod("translation value is not text".to_owned()));
                };
                let slot = match key.as_str() {
                    "name" => &mut name,
                    "description" => &mut description,
                    _ => continue,
                };
                if slot.is_none() || !value.is_empty() {
                    *slot = Some(value);
                }
            }
        }
        if let Some(name) = name {
            self.name = name;
        }
        if let Some(description) = description {
            self.description = description;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(text: &str) -> Result<ModInfo, InvalidMod> {
        let exists = |name: &str| name == "in42.png";
        read_mod_info(
            text,
            &PictureFolders {
                version_folder: "mod/42",
                common_folder: "mod/common",
                exists_in_version_folder: &exists,
            },
        )
    }

    #[test]
    fn an_earlier_key_hides_a_later_one_on_the_same_line() {
        let info = read("description=has name=inside\nid=zzm_id=x\nname=A name=B\n").unwrap();
        assert_eq!(info.name, "A B");
        assert_eq!(info.description, "");
        assert_eq!(info.id, "zzm_x");
        assert_eq!(read("# note name=x\n").unwrap().name, "# note x");
    }

    #[test]
    fn id_and_version_bounds_need_the_key_at_the_line_start_and_a_byte_order_mark_is_kept() {
        assert_eq!(read(" id=zzm\n").unwrap().id, "undefined_id");
        assert_eq!(read("\u{feff}id=zzm\n").unwrap().id, "undefined_id");
        assert!(
            read("\u{feff}name=N\n")
                .unwrap()
                .name
                .starts_with('\u{feff}')
        );
        assert_eq!(read("id=  zzm  \n").unwrap().id, "zzm");
    }

    #[test]
    fn lists_keep_empty_and_untrimmed_pieces_and_drop_backslashes() {
        let info = read("require=a\\\n").unwrap();
        assert_eq!(info.require, Some(vec!["a".to_owned()]));
        let info = read("require=a,,b, c\nincompatible=\n").unwrap();
        assert_eq!(
            info.require,
            Some(vec!["a".into(), String::new(), "b".into(), " c".into()])
        );
        assert_eq!(info.incompatible, Some(vec![String::new()]));
    }

    #[test]
    fn urls_are_limited_to_the_allowed_sites() {
        assert_eq!(
            read("url=https://pzwiki.net/foo\n").unwrap().url,
            "https://pzwiki.net/foo"
        );
        for bad in [
            "url=https://steamcommunity.com.evil.example\n",
            "url=HTTPS://pzwiki.net\n",
            "url= https://pzwiki.net\n",
        ] {
            assert_eq!(read(bad).unwrap().url, "");
        }
    }

    #[test]
    fn bad_pack_tiledef_and_version_lines_make_the_mod_invalid() {
        for bad in [
            "pack=\n",
            "pack=ztype=ui\n",
            "tiledef=a\n",
            "tiledef=a 99\n",
            "tiledef=a 8190\n",
            "tiledef=a b\n",
            "tiledef=a 100 c\n",
            "versionMin=42\n",
            "versionMin=-42.0\n",
            "versionMax=42.1000\n",
        ] {
            assert!(read(bad).is_err(), "{bad:?}");
        }
        let ok = read("tiledef=  a   100  \npack=x type=ui\npack=f.floor\nversionMax=042.021xyz\nversionMin=  \n").unwrap();
        assert_eq!((ok.tile_def_count, ok.pack_count), (1, 2));
        assert_eq!(ok.version_max.unwrap().text(), "42.21xyz");
    }

    #[test]
    fn pictures_are_found_in_the_version_folder_else_assumed_in_common() {
        let info = read("poster=in42.png\nposter=other.png\nposter=  \nicon=in42.png\n").unwrap();
        assert_eq!(info.posters, ["mod/42/in42.png", "mod/common/other.png"]);
        assert_eq!(info.icon, "mod/42/in42.png");
    }

    #[test]
    fn game_version_bounds_compare_major_and_minor_only() {
        let bounded = |min: &str, max: &str| ModInfo {
            version_min: parse_bound(min),
            version_max: parse_bound(max),
            ..ModInfo::default()
        };
        assert!(!bounded("42.23", "").fits_game_version());
        assert!(bounded("42.22", "42.22.1").fits_game_version());
        assert!(!bounded("42.22", "42.21").fits_game_version());
    }

    #[test]
    fn translation_files_replace_name_and_description_unless_empty() {
        let mut info = read("name=From info\ndescription=D\n").unwrap();
        info.apply_translation_files(&[
            "{\"name\": \"T1\", \"description\": \"\"}".to_owned(),
            "{\"name\": \"\"}".to_owned(),
        ])
        .unwrap();
        assert_eq!((info.name.as_str(), info.description.as_str()), ("T1", ""));
        assert!(
            info.apply_translation_files(&["{\"name\": 5}".to_owned()])
                .is_err()
        );
    }
}
