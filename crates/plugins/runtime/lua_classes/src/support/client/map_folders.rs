//! The map folders of the install and the groups they make (spec/ui/core-and-misc-api.md N11): the folders below `media/maps` that have a `map.info`, the groups
//! that the `lots=` lines of those files join, the folders of the world map setting and the spawn region records of them.

use std::path::Path;

// pzr:dev D250 the map folders are those of the installed game only: no mod's `media/maps` is read
/// The folder of the maps below the install.
pub const MAPS_FOLDER: &str = "media/maps";
/// The file that makes a folder a map.
const MAP_INFO_FILE: &str = "map.info";
/// The file with the places the player may start at.
const SPAWN_POINTS_FILE: &str = "spawnpoints.lua";
/// The folder that holds the challenges' maps, which is not a map itself.
const CHALLENGE_MAPS_FOLDER: &str = "challengemaps";
/// The line of `map.info` that names the maps this map is built on.
const LOTS_KEY: &str = "lots";
/// The world map setting that means "whatever the groups make".
pub const DEFAULT_MAP: &str = "DEFAULT";
/// The text that joins folders in the map setting.
pub const MAP_SEPARATOR: char = ';';

/// One map of the install: its folder name and the maps it names in its `lots=` lines.
#[derive(Clone, Debug, PartialEq, Eq)]
struct MapEntry {
	folder: String,
	lots: Vec<String>,
}

/// The maps of the install in the order the file system lists them.
fn maps_of(install: &Path) -> Vec<MapEntry> {
	let Ok(listing) = std::fs::read_dir(install.join(MAPS_FOLDER)) else {
		return Vec::new();
	};
	let mut maps = Vec::new();
	for entry in listing.flatten() {
		let folder = entry.file_name().to_string_lossy().into_owned();
		let info = std::fs::read_to_string(entry.path().join(MAP_INFO_FILE));
		match info {
			Ok(text) if folder != CHALLENGE_MAPS_FOLDER => maps.push(MapEntry {
				folder,
				lots: lots_of(&text),
			}),
			_ => {}
		}
	}
	maps
}

/// The maps a `map.info` names in its `lots=` lines (read line by line, trimmed).
fn lots_of(text: &str) -> Vec<String> {
	text.lines()
		.filter_map(|line| line.trim().split_once('='))
		.filter(|(key, _)| key.trim() == LOTS_KEY)
		.map(|(_, value)| value.trim().to_owned())
		.collect()
}

/// The groups of the challenges' maps: each folder `challengemaps/<name>` with a `map.info` is a group of its own (`createGroups` over the mods, asked to include them).
pub fn challenge_map_groups(install: &Path) -> Vec<Vec<String>> {
	let folder = install.join(MAPS_FOLDER).join(CHALLENGE_MAPS_FOLDER);
	let Ok(listing) = std::fs::read_dir(&folder) else {
		return Vec::new();
	};
	let mut names: Vec<String> = listing
		.flatten()
		.filter(|entry| entry.path().join(MAP_INFO_FILE).is_file())
		.map(|entry| entry.file_name().to_string_lossy().into_owned())
		.collect();
	names.sort();
	names.into_iter().map(|name| vec![format!("{CHALLENGE_MAPS_FOLDER}/{name}")]).collect()
}

/// The groups of map folders: maps that name each other in `lots=` lines are one group. Within a group the maps that build on others come first in the file
/// system's order and the maps they build on last; groups follow the order their first map was listed in.
pub fn map_groups(install: &Path) -> Vec<Vec<String>> {
	let maps = maps_of(install);
	let mut groups: Vec<Vec<MapEntry>> = Vec::new();
	for map in &maps {
		let joined = groups.iter().position(|group| joins(group, map));
		match joined {
			Some(at) => groups[at].push(map.clone()),
			None => groups.push(vec![map.clone()]),
		}
	}
	merge_connected(&mut groups);
	groups.iter().map(|group| ordered(group)).collect()
}

fn joins(
	group: &[MapEntry],
	map: &MapEntry,
) -> bool {
	group.iter().any(|member| {
		map.lots.contains(&member.folder)
			|| member.lots.contains(&map.folder)
			|| member.lots.iter().any(|lot| map.lots.contains(lot))
	})
}

/// Groups made one map at a time can still touch each other afterwards: they are merged until none do.
fn merge_connected(groups: &mut Vec<Vec<MapEntry>>) {
	let mut at = 0;
	while at < groups.len() {
		let touching = (at + 1..groups.len())
			.find(|other| groups[*other].iter().any(|map| joins(&groups[at], map)));
		match touching {
			Some(other) => {
				let moved = groups.remove(other);
				groups[at].extend(moved);
			}
			None => at += 1,
		}
	}
}

fn ordered(group: &[MapEntry]) -> Vec<String> {
	let builds_on_others = group.iter().filter(|map| !map.lots.is_empty());
	let base_maps = group.iter().filter(|map| map.lots.is_empty());
	builds_on_others.chain(base_maps).map(|map| map.folder.clone()).collect()
}

/// The folders of the world map setting: the text split at `;` and trimmed, and for the default setting the folders of the one group the install has.
pub fn map_setting_folders(
	install: &Path,
	setting: &str,
) -> Result<Vec<String>, String> {
	if setting != DEFAULT_MAP {
		return Ok(setting.split(MAP_SEPARATOR).map(|part| part.trim().to_owned()).collect());
	}
	let mut groups = map_groups(install);
	if groups.len() > 1 {
		return Err(
			"the default map setting is ambiguous: the install has several map groups".to_owned()
		);
	}
	Ok(groups.pop().unwrap_or_default())
}

/// The spawn region records `(name, file)` of the folders of a map setting that have a `spawnpoints.lua`.
pub fn spawn_regions(
	install: &Path,
	setting: &str,
) -> Result<Vec<(String, String)>, String> {
	let folders = map_setting_folders(install, setting)?;
	Ok(folders
		.into_iter()
		.filter(|folder| install.join(MAPS_FOLDER).join(folder).join(SPAWN_POINTS_FILE).is_file())
		.map(|folder| {
			let file = format!("{MAPS_FOLDER}/{folder}/{SPAWN_POINTS_FILE}");
			(folder, file)
		})
		.collect())
}

#[cfg(test)]
mod tests {
	use super::*;

	fn entry(
		folder: &str,
		lots: &[&str],
	) -> MapEntry {
		MapEntry {
			folder: folder.to_owned(),
			lots: lots.iter().map(|lot| (*lot).to_owned()).collect(),
		}
	}

	#[test]
	fn the_maps_that_build_on_a_base_map_come_before_it_in_one_group() {
		let mut groups =
			vec![vec![entry("A", &["Base"]), entry("B", &["Base"]), entry("Base", &[])]];
		merge_connected(&mut groups);
		assert_eq!(ordered(&groups[0]), ["A", "B", "Base"]);
	}

	#[test]
	fn a_group_made_late_joins_the_one_that_its_base_belongs_to() {
		let a = vec![entry("A", &["Base"])];
		let base = vec![entry("Base", &[])];
		let mut groups = vec![a, base];
		merge_connected(&mut groups);
		assert_eq!(groups.len(), 1);
	}

	#[test]
	fn lots_lines_are_read_trimmed_and_other_keys_ignored() {
		assert_eq!(lots_of("title=x\nlots= Muldraugh, KY \nzoomS=1\n"), ["Muldraugh, KY"]);
	}

	#[test]
	fn a_map_setting_is_split_at_the_semicolons() {
		let folders = map_setting_folders(Path::new("/nowhere"), "A; B ;C").unwrap();
		assert_eq!(folders, ["A", "B", "C"]);
	}
}
