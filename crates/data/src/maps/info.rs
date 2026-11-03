//! A map folder's `map.info` and the folder list the `Map` setting names (spec map-files.md I1, D1, D2).

/// I1: the description of a map folder.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MapInfo {
    pub title: Option<String>,
    /// Folders this one loads after itself (`lots=`, each trimmed), in file order.
    pub lots: Vec<String>,
    /// Repeated `description=` lines joined without a separator.
    pub description: Option<String>,
    /// `fixed2x=true` (any letter case); without it the folder is an old-format map (P8).
    pub fixed_2x: bool,
    pub zoom_x: Option<f64>,
    pub zoom_y: Option<f64>,
    pub zoom_s: Option<f64>,
    pub demo_video: Option<String>,
    /// The game mode id, without a `GameMode.` prefix.
    pub only_for_game_mode: Option<String>,
}

/// I1: the prefix a game mode id may carry.
const GAME_MODE_PREFIX: &str = "GameMode.";
/// D1: the separator of the list form of the `Map` setting.
const MAP_LIST_SEPARATOR: char = ';';

/// I1: reads `key=value` lines; each line trimmed, the key is the text before the first `=`, other lines ignored.
pub fn read_map_info(text: &str) -> MapInfo {
    let mut info = MapInfo::default();
    for line in text.lines().map(str::trim) {
        if let Some((key, value)) = line.split_once('=') {
            apply_map_info_line(&mut info, key, value);
        }
    }
    info
}

fn apply_map_info_line(info: &mut MapInfo, key: &str, value: &str) {
    match key {
        "title" => info.title = Some(value.to_owned()),
        "lots" => info.lots.push(value.trim().to_owned()),
        "description" => info
            .description
            .get_or_insert_with(String::new)
            .push_str(value),
        "fixed2x" => info.fixed_2x = value.trim().eq_ignore_ascii_case("true"),
        "zoomX" => info.zoom_x = value.trim().parse().ok(),
        "zoomY" => info.zoom_y = value.trim().parse().ok(),
        "zoomS" => info.zoom_s = value.trim().parse().ok(),
        "demoVideo" => info.demo_video = Some(value.to_owned()),
        "only_for_game_mode" => {
            let mode = value.strip_prefix(GAME_MODE_PREFIX).unwrap_or(value);
            info.only_for_game_mode = Some(mode.to_owned());
        }
        _ => {}
    }
}

/// D1: the folders a `Map` setting loads, in priority order (first is highest). `map_info` gives a folder's
/// `map.info`, or `None` when the folder has none (it is then not a map folder, D1, D2).
pub fn lot_directories(setting: &str, map_info: impl Fn(&str) -> Option<MapInfo>) -> Vec<String> {
    if setting.contains(MAP_LIST_SEPARATOR) {
        return listed_folders(setting);
    }
    let mut taken = Vec::new();
    take_folder_and_its_lots(setting, &map_info, &mut taken);
    taken
}

/// D1, list form: each part trimmed, empty parts and repeats dropped, nothing else added.
fn listed_folders(setting: &str) -> Vec<String> {
    let mut taken: Vec<String> = Vec::new();
    for part in setting.split(MAP_LIST_SEPARATOR).map(str::trim) {
        if !part.is_empty() && !taken.iter().any(|t| t == part) {
            taken.push(part.to_owned());
        }
    }
    taken
}

/// D1: the folder, then depth first in file order each folder its `lots=` lines name, skipping folders already
/// taken and folders without `map.info`. A loop of `lots=` lines ends at the folders already taken.
fn take_folder_and_its_lots(
    name: &str,
    map_info: &impl Fn(&str) -> Option<MapInfo>,
    taken: &mut Vec<String>,
) {
    if taken.iter().any(|t| t == name) {
        return;
    }
    let Some(info) = map_info(name) else {
        return;
    };
    taken.push(name.to_owned());
    for lot in &info.lots {
        take_folder_and_its_lots(lot, map_info, taken);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn map_info_keys_are_read_and_other_lines_ignored() {
        let text = " title=Town \nlots= Base Map \nlots=Other\ndescription=a\ndescription=b=c\n\
                    fixed2x=TRUE\nzoomX=12.5\nzoomY=x\nonly_for_game_mode=GameMode.Tutorial\nnoise\n=x\n";
        let info = read_map_info(text);
        assert_eq!(info.title.as_deref(), Some("Town"));
        assert_eq!(info.lots, ["Base Map", "Other"]);
        assert_eq!(info.description.as_deref(), Some("ab=c"));
        assert!(info.fixed_2x);
        assert_eq!(info.zoom_x, Some(12.5));
        assert_eq!(info.zoom_y, None);
        assert_eq!(info.only_for_game_mode.as_deref(), Some("Tutorial"));
        assert!(!read_map_info("fixed2x=yes").fixed_2x);
    }

    fn infos(name: &str) -> Option<MapInfo> {
        let lots: &[&str] = match name {
            "Town" => &["Base", "Missing", "Side"],
            "Side" => &["Base", "Town"],
            "Base" => &[],
            _ => return None,
        };
        Some(MapInfo {
            lots: lots.iter().map(|s| (*s).to_owned()).collect(),
            ..MapInfo::default()
        })
    }

    #[test]
    fn a_single_folder_takes_its_lots_depth_first_once_each() {
        assert_eq!(lot_directories("Town", infos), ["Town", "Base", "Side"]);
        assert_eq!(lot_directories("Missing", infos), Vec::<String>::new());
    }

    #[test]
    fn a_list_setting_is_taken_as_written_without_lots() {
        assert_eq!(
            lot_directories(" Side ;; Base;Side;Nowhere", infos),
            ["Side", "Base", "Nowhere"]
        );
    }
}
