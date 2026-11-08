//! Where a new player starts (spec `spec/data/map-extras.md` S4): the `SpawnPoint` server option, the draw from the
//! spawn region's list for the player's profession, the draw from the list of all points when nothing else gave a
//! point, and the safehouse respawn.
//!
//! The draw is uniform over the whole list. The one rule that is not, "the last point of a list is never chosen"
//! (quirk Q067, registry switch `quirk-spawn-last-point`), is behind [`SpawnSwitches`]; the faithful profile has it
//! on and the clean profile off. Parity of the draw is statistical: the generator is the world's own, not the
//! original's, so only the set of points that can be chosen and their shares are the same.

use pz_core::WorldRng;
use pz_data_maps::spawn_points::{ProfessionPoints, SpawnRegion, SpawnSquare};

/// Side of the block of squares around the middle of the map that a `center` point draws a square from (S4d).
pub const MAP_CENTER_BLOCK_SQUARES: i32 = 32;
/// S4b: the option text that means "not set".
pub const DEFAULT_SPAWN_OPTION: &str = "0,0,0";
/// S4a: region names that start with this and a digit 1 to 4 ask to spawn next to that player's slot.
const WITH_PLAYER_PREFIX: &str = "WithPlayer";
const WITH_PLAYER_SLOTS: std::ops::RangeInclusive<u8> = 1..=4;

/// The run-time switches of the spawn draw (registry `docs/parity/fixes.md`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SpawnSwitches {
	/// `quirk-spawn-last-point` (Q067): the last point of a list is never drawn, and a list of one or two points
	/// always gives its first. Server-side. Off draws uniformly over every point.
	pub last_point_never_drawn: bool,
}

impl SpawnSwitches {
	/// The faithful profile: every quirk on.
	pub const FAITHFUL: SpawnSwitches = SpawnSwitches {
		last_point_never_drawn: true,
	};
	/// The clean profile: every quirk off.
	pub const CLEAN: SpawnSwitches = SpawnSwitches {
		last_point_never_drawn: false,
	};
}

/// What the `SpawnPoint` server option says (S4b).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpawnOption {
	/// Empty or the default `0,0,0`: the draw decides.
	Unset,
	/// Three whole numbers: every player gets this square (x, y, level).
	Point(i32, i32, i32),
	/// Anything else: logged, and the draw of the fallback list decides.
	Invalid,
}

/// S4b: reads the option text. Parts are trimmed of blanks and must be whole numbers that fit 32 bits, with an
/// optional sign; the text must have exactly three parts.
pub fn read_spawn_option(text: &str) -> SpawnOption {
	if text.trim().is_empty() || text == DEFAULT_SPAWN_OPTION {
		return SpawnOption::Unset;
	}
	let parts: Vec<&str> = text.split(',').collect();
	let [x, y, level] = parts.as_slice() else {
		return SpawnOption::Invalid;
	};
	match (whole_number(x), whole_number(y), whole_number(level)) {
		(Some(x), Some(y), Some(level)) => SpawnOption::Point(x, y, level),
		_ => SpawnOption::Invalid,
	}
}

fn whole_number(part: &str) -> Option<i32> {
	let part = part.trim();
	let digits = part.strip_prefix(['+', '-']).unwrap_or(part);
	if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
		return None;
	}
	part.parse().ok()
}

/// S4b: the line the server logs for an option it cannot read.
pub fn invalid_option_message(text: &str) -> String {
	format!("SpawnPoint must be x,y,z, got \"{text}\"")
}

/// S4a: the player slot (1 to 4) a region name asks to spawn next to, when it has that form.
pub fn with_player_slot(region_name: &str) -> Option<u8> {
	let digit = region_name.strip_prefix(WITH_PLAYER_PREFIX)?.chars().next()?;
	let slot = u8::try_from(digit.to_digit(10)?).ok()?;
	WITH_PLAYER_SLOTS.contains(&slot).then_some(slot)
}

/// The key a profession id has in a point file: the part after the colon (`base:unemployed` gives `unemployed`).
pub fn profession_key(profession_id: &str) -> &str {
	profession_id.rsplit_once(':').map_or(profession_id, |(_, key)| key)
}

/// A player's safehouse that allows respawning in it (S4e); the server has already checked the option.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SafehouseArea {
	pub x: i32,
	pub y: i32,
	pub width: i32,
	pub height: i32,
}

impl SafehouseArea {
	/// S4e: the corner plus half the height in x and half the width in y (the two halves are swapped), level 0.
	fn respawn_square(&self) -> (i32, i32, i32) {
		(self.x + self.height / 2, self.y + self.width / 2, 0)
	}
}

/// What the create-player request names, with the facts only the server knows already resolved.
#[derive(Debug, Clone, Copy)]
pub struct SpawnRequest<'a> {
	/// The spawn region the player picked.
	pub region_name: &'a str,
	/// The profession id, such as `base:unemployed`.
	pub profession_id: &'a str,
	/// S4a: the square of the player named by a `WithPlayerN` region, when the server options allow it and that
	/// player is connected.
	pub with_player_square: Option<(i32, i32, i32)>,
	/// S4e: the player's safehouse, when respawning in it is allowed.
	pub safehouse: Option<SafehouseArea>,
}

/// What the server knows about spawning when it handles a request.
#[derive(Debug, Clone, Copy)]
pub struct SpawnRules<'a> {
	pub regions: &'a [SpawnRegion],
	/// The `SpawnPoint` server option as written.
	pub option_text: &'a str,
	/// The south-west square of the block a `center` point draws from.
	pub map_center_block: (i32, i32),
	pub switches: SpawnSwitches,
}

/// Which rule gave the point.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpawnSource {
	NextToPlayer,
	ServerOption,
	RegionList,
	AllPointsList,
	Safehouse,
	/// No rule gave a point and no region has any: the player starts at 0, 0, 0.
	Nothing,
}

/// The square a new player starts on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChosenSpawn {
	pub square: (i32, i32, i32),
	pub source: SpawnSource,
	/// Lines the server logs on the way.
	pub problems: Vec<String>,
}

impl ChosenSpawn {
	/// S4f: the player stands at the centre of the square.
	pub fn standing_position(&self) -> (f64, f64, f64) {
		let (x, y, level) = self.square;
		(f64::from(x) + 0.5, f64::from(y) + 0.5, f64::from(level))
	}
}

/// S4: the square a new player starts on.
pub fn choose_spawn(
	rules: &SpawnRules,
	request: &SpawnRequest,
	rng: &mut WorldRng,
) -> ChosenSpawn {
	let mut problems = Vec::new();
	let mut chosen = point_from_player_or_option(rules, request, &mut problems);
	if chosen.is_none() {
		chosen = point_from_region_list(rules, request, rng);
	}
	let mut chosen = chosen.filter(|(square, _)| !is_unset_square(*square));
	if chosen.is_none() {
		chosen = point_from_all_points(rules, rng).map(|s| (s, SpawnSource::AllPointsList));
	}
	if let Some(area) = request.safehouse {
		chosen = Some((area.respawn_square(), SpawnSource::Safehouse));
	}
	let (square, source) = chosen.unwrap_or(((0, 0, 0), SpawnSource::Nothing));
	ChosenSpawn {
		square,
		source,
		problems,
	}
}

/// A square whose x and y are both 0 counts as "no point yet" (S4d).
fn is_unset_square((x, y, _level): (i32, i32, i32)) -> bool {
	x == 0 && y == 0
}

/// S4a and S4b.
fn point_from_player_or_option(
	rules: &SpawnRules,
	request: &SpawnRequest,
	problems: &mut Vec<String>,
) -> Option<((i32, i32, i32), SpawnSource)> {
	if with_player_slot(request.region_name).is_some()
		&& let Some(square) = request.with_player_square
	{
		return Some((square, SpawnSource::NextToPlayer));
	}
	match read_spawn_option(rules.option_text) {
		SpawnOption::Point(x, y, level) => Some(((x, y, level), SpawnSource::ServerOption)),
		SpawnOption::Invalid => {
			problems.push(invalid_option_message(rules.option_text));
			None
		}
		SpawnOption::Unset => None,
	}
}

/// S4c: the region by exact name, the profession's list (or `unemployed`'s), one draw.
fn point_from_region_list(
	rules: &SpawnRules,
	request: &SpawnRequest,
	rng: &mut WorldRng,
) -> Option<((i32, i32, i32), SpawnSource)> {
	let region = rules.regions.iter().find(|region| region.name == request.region_name)?;
	let list = region.points.list_for_player(profession_key(request.profession_id));
	let index = draw_index(list.len(), rules.switches, rng)?;
	let square = square_of(list[index].square()?, rules.map_center_block, rng);
	Some((square, SpawnSource::RegionList))
}

/// S4d: one draw from the distinct points of every list of every region, or the option's point alone.
fn point_from_all_points(
	rules: &SpawnRules,
	rng: &mut WorldRng,
) -> Option<(i32, i32, i32)> {
	let candidates = match read_spawn_option(rules.option_text) {
		SpawnOption::Point(x, y, level) => vec![SpawnSquare::Square(x, y, level)],
		_ => all_distinct_points(rules.regions),
	};
	let index = draw_index(candidates.len(), rules.switches, rng)?;
	Some(square_of(candidates[index], rules.map_center_block, rng))
}

/// Every point that gives a square, once, in the order the regions and their lists are read.
pub fn all_distinct_points(regions: &[SpawnRegion]) -> Vec<SpawnSquare> {
	let mut distinct: Vec<SpawnSquare> = Vec::new();
	for region in regions {
		for (_profession, points) in &region.points.professions {
			let ProfessionPoints::List(list) = points else {
				continue;
			};
			for square in list.iter().filter_map(|point| point.square()) {
				if !distinct.contains(&square) {
					distinct.push(square);
				}
			}
		}
	}
	distinct
}

/// The index of the drawn entry of a list of `length`; `None` for an empty list. With the quirk on the last
/// entry is left out of the draw, so a list of one or two entries always gives the first (S4c).
pub fn draw_index(
	length: usize,
	switches: SpawnSwitches,
	rng: &mut WorldRng,
) -> Option<usize> {
	if length == 0 {
		return None;
	}
	// pzr:quirk Q067 faithful.sim.spawn the last point of the profession's list is never drawn, so a list of one or two gives the first
	let drawable = if switches.last_point_never_drawn {
		(length - 1).max(1)
	} else {
		length
	};
	Some(rng.below(drawable as u64) as usize)
}

/// A point's square; a `center` point draws a square of the block around the middle of the map (S4d).
fn square_of(
	point: SpawnSquare,
	(block_x, block_y): (i32, i32),
	rng: &mut WorldRng,
) -> (i32, i32, i32) {
	match point {
		SpawnSquare::Square(x, y, level) => (x, y, level),
		SpawnSquare::MapCenter => {
			let side = MAP_CENTER_BLOCK_SQUARES as u64;
			let x = block_x + rng.below(side) as i32;
			let y = block_y + rng.below(side) as i32;
			(x, y, 0)
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use pz_data_maps::spawn_points::{FALLBACK_PROFESSION, PointFileSource, read_spawn_regions};
	use std::collections::HashMap;

	struct NoFiles;
	impl PointFileSource for NoFiles {
		fn install_file(
			&self,
			_path: &str,
		) -> Option<String> {
			None
		}
		fn server_file(
			&self,
			_name: &str,
		) -> Option<String> {
			None
		}
	}

	fn regions_text(lists: &[(&str, &[(i32, i32)])]) -> String {
		let mut text = String::from("function SpawnRegions() return {\n");
		for (name, points) in lists {
			let points: Vec<String> =
				points.iter().map(|(x, y)| format!("{{ posX = {x}, posY = {y} }}")).collect();
			text += &format!(
				"{{ name = \"{name}\", points = {{ unemployed = {{ {} }} }} }},\n",
				points.join(", ")
			);
		}
		text + "} end"
	}

	fn regions(lists: &[(&str, &[(i32, i32)])]) -> Vec<SpawnRegion> {
		read_spawn_regions(&regions_text(lists), &NoFiles).unwrap().regions
	}

	fn request<'a>(region: &'a str) -> SpawnRequest<'a> {
		SpawnRequest {
			region_name: region,
			profession_id: "base:unemployed",
			with_player_square: None,
			safehouse: None,
		}
	}

	fn rules<'a>(
		regions: &'a [SpawnRegion],
		option: &'a str,
		switches: SpawnSwitches,
	) -> SpawnRules<'a> {
		SpawnRules {
			regions,
			option_text: option,
			map_center_block: (5000, 6000),
			switches,
		}
	}

	fn draw_many(
		rules: &SpawnRules,
		request: &SpawnRequest,
		seed: u64,
		count: usize,
	) -> HashMap<(i32, i32, i32), usize> {
		let mut rng = WorldRng::from_seed(seed);
		let mut shares = HashMap::new();
		for _ in 0..count {
			*shares.entry(choose_spawn(rules, request, &mut rng).square).or_default() += 1;
		}
		shares
	}

	const TEN_POINTS: [(i32, i32); 10] =
		[(1, 1), (2, 1), (3, 1), (4, 1), (5, 1), (6, 1), (7, 1), (8, 1), (9, 1), (10, 1)];

	#[test]
	fn the_option_reads_three_whole_numbers_and_trims_blanks() {
		assert_eq!(read_spawn_option(" 10701 , 9401 , 2"), SpawnOption::Point(10701, 9401, 2));
		assert_eq!(read_spawn_option("-5,+6,-1"), SpawnOption::Point(-5, 6, -1));
		assert_eq!(read_spawn_option("0,0,5"), SpawnOption::Point(0, 0, 5));
	}

	#[test]
	fn an_empty_or_default_option_is_unset() {
		assert_eq!(read_spawn_option(""), SpawnOption::Unset);
		assert_eq!(read_spawn_option("   "), SpawnOption::Unset);
		assert_eq!(read_spawn_option("0,0,0"), SpawnOption::Unset);
	}

	#[test]
	fn a_malformed_option_is_invalid() {
		for text in [
			"10700,9400",
			"1,2,3,4",
			"a,b,c",
			"1,,3",
			"1.5,2,3",
			"99999999999,1,1",
			",,",
			"-,1,1",
			"1;2;3",
		] {
			assert_eq!(read_spawn_option(text), SpawnOption::Invalid, "{text:?}");
		}
		assert_eq!(
			invalid_option_message("10700,9400"),
			"SpawnPoint must be x,y,z, got \"10700,9400\""
		);
	}

	#[test]
	fn with_player_regions_need_a_slot_from_one_to_four() {
		assert_eq!(with_player_slot("WithPlayer1"), Some(1));
		assert_eq!(with_player_slot("WithPlayer4 extra"), Some(4));
		assert_eq!(with_player_slot("WithPlayer0"), None);
		assert_eq!(with_player_slot("WithPlayer5"), None);
		assert_eq!(with_player_slot("WithPlayer"), None);
		assert_eq!(with_player_slot("Muldraugh, KY"), None);
		assert_eq!(with_player_slot(""), None);
	}

	#[test]
	fn the_profession_key_is_the_part_after_the_colon() {
		assert_eq!(profession_key("base:unemployed"), "unemployed");
		assert_eq!(profession_key("unemployed"), "unemployed");
		assert_eq!(profession_key("mod:a:b"), "b");
	}

	#[test]
	fn the_faithful_draw_never_chooses_the_last_point_and_the_rest_are_even() {
		let regions = regions(&[("Town", &TEN_POINTS)]);
		let shares =
			draw_many(&rules(&regions, "", SpawnSwitches::FAITHFUL), &request("Town"), 7, 9000);
		assert!(!shares.contains_key(&(10, 1, 0)));
		assert_eq!(shares.len(), 9);
		for (square, count) in shares {
			assert!(count.abs_diff(1000) < 150, "{square:?} drawn {count} times");
		}
	}

	#[test]
	fn the_clean_draw_reaches_every_point() {
		let regions = regions(&[("Town", &TEN_POINTS)]);
		let shares =
			draw_many(&rules(&regions, "", SpawnSwitches::CLEAN), &request("Town"), 7, 10000);
		assert_eq!(shares.len(), 10);
		assert!(shares[&(10, 1, 0)].abs_diff(1000) < 150);
	}

	#[test]
	fn lists_of_one_or_two_points_give_the_first_when_the_quirk_is_on() {
		let regions = regions(&[("One", &[(3, 3)]), ("Two", &[(4, 4), (5, 5)])]);
		let faithful = rules(&regions, "", SpawnSwitches::FAITHFUL);
		assert_eq!(draw_many(&faithful, &request("One"), 1, 50), HashMap::from([((3, 3, 0), 50)]));
		assert_eq!(draw_many(&faithful, &request("Two"), 1, 50), HashMap::from([((4, 4, 0), 50)]));
		let clean = rules(&regions, "", SpawnSwitches::CLEAN);
		assert_eq!(draw_many(&clean, &request("Two"), 1, 400).len(), 2);
	}

	#[test]
	fn the_same_seed_draws_the_same_points() {
		let regions = regions(&[("Town", &TEN_POINTS)]);
		let rules = rules(&regions, "", SpawnSwitches::FAITHFUL);
		let mut first = WorldRng::from_seed(99);
		let mut second = WorldRng::from_seed(99);
		for _ in 0..20 {
			assert_eq!(
				choose_spawn(&rules, &request("Town"), &mut first),
				choose_spawn(&rules, &request("Town"), &mut second)
			);
		}
	}

	#[test]
	fn a_valid_option_gives_every_player_its_square_whatever_the_region() {
		let regions = regions(&[("Town", &TEN_POINTS)]);
		let rules = rules(&regions, " 10701 , 9401 , 2", SpawnSwitches::FAITHFUL);
		let mut rng = WorldRng::from_seed(3);
		for region in ["Town", "Nowhere", ""] {
			let chosen = choose_spawn(&rules, &request(region), &mut rng);
			assert_eq!(chosen.square, (10701, 9401, 2));
			assert_eq!(chosen.source, SpawnSource::ServerOption);
			assert_eq!(chosen.standing_position(), (10701.5, 9401.5, 2.0));
		}
	}

	#[test]
	fn an_option_at_the_origin_is_the_only_candidate_of_the_fallback_list() {
		let regions = regions(&[("Town", &TEN_POINTS)]);
		let rules = rules(&regions, "0,0,4", SpawnSwitches::FAITHFUL);
		let chosen = choose_spawn(&rules, &request("Town"), &mut WorldRng::from_seed(3));
		assert_eq!(chosen.square, (0, 0, 4));
		assert_eq!(chosen.source, SpawnSource::AllPointsList);
	}

	#[test]
	fn an_invalid_option_is_logged_and_the_fallback_list_decides() {
		let regions = regions(&[("A", &[(1, 1), (2, 2)]), ("B", &[(3, 3), (4, 4)])]);
		let rules = rules(&regions, "10700,9400", SpawnSwitches::FAITHFUL);
		let mut rng = WorldRng::from_seed(5);
		let mut seen = std::collections::HashSet::new();
		for _ in 0..300 {
			let chosen = choose_spawn(&rules, &request("Nowhere"), &mut rng);
			assert_eq!(chosen.source, SpawnSource::AllPointsList);
			assert_eq!(chosen.problems.len(), 1);
			seen.insert(chosen.square);
		}
		assert_eq!(
			seen,
			std::collections::HashSet::from([(1, 1, 0), (2, 2, 0), (3, 3, 0)]),
			"the last of the four is never drawn"
		);
	}

	#[test]
	fn a_point_at_the_origin_falls_back_to_the_list_of_all_points() {
		let regions = regions(&[("A", &[(0, 0)]), ("B", &[(8, 8)])]);
		let rules = rules(&regions, "", SpawnSwitches::CLEAN);
		for region in ["A", "Unknown"] {
			let shares = draw_many(&rules, &request(region), 11, 200);
			assert_eq!(shares.len(), 2, "{region}: both points can be drawn");
			assert!(shares.contains_key(&(8, 8, 0)));
		}
	}

	#[test]
	fn a_profession_without_a_list_uses_the_unemployed_list() {
		let regions = regions(&[("A", &[(4, 4), (5, 5)])]);
		let rules = rules(&regions, "", SpawnSwitches::FAITHFUL);
		let request = SpawnRequest {
			profession_id: "base:chef",
			..request("A")
		};
		let chosen = choose_spawn(&rules, &request, &mut WorldRng::from_seed(1));
		assert_eq!(chosen.square, (4, 4, 0));
		assert_eq!(FALLBACK_PROFESSION, "unemployed");
	}

	#[test]
	fn no_regions_at_all_leaves_the_player_at_the_origin() {
		let rules = rules(&[], "", SpawnSwitches::FAITHFUL);
		let chosen = choose_spawn(&rules, &request("A"), &mut WorldRng::from_seed(1));
		assert_eq!(chosen.square, (0, 0, 0));
		assert_eq!(chosen.source, SpawnSource::Nothing);
	}

	#[test]
	fn a_with_player_region_uses_that_players_square_when_allowed() {
		let regions = regions(&[("A", &TEN_POINTS)]);
		let rules = rules(&regions, "", SpawnSwitches::FAITHFUL);
		let near = SpawnRequest {
			with_player_square: Some((100, 200, 1)),
			..request("WithPlayer2")
		};
		let chosen = choose_spawn(&rules, &near, &mut WorldRng::from_seed(1));
		assert_eq!((chosen.square, chosen.source), ((100, 200, 1), SpawnSource::NextToPlayer));
		let not_allowed = request("WithPlayer2");
		let chosen = choose_spawn(&rules, &not_allowed, &mut WorldRng::from_seed(1));
		assert_eq!(chosen.source, SpawnSource::AllPointsList);
	}

	#[test]
	fn a_safehouse_that_allows_respawn_wins_and_swaps_the_halves() {
		let regions = regions(&[("A", &TEN_POINTS)]);
		let rules = rules(&regions, "", SpawnSwitches::FAITHFUL);
		let request = SpawnRequest {
			safehouse: Some(SafehouseArea {
				x: 1000,
				y: 2000,
				width: 10,
				height: 6,
			}),
			..request("A")
		};
		let chosen = choose_spawn(&rules, &request, &mut WorldRng::from_seed(1));
		assert_eq!((chosen.square, chosen.source), ((1003, 2005, 0), SpawnSource::Safehouse));
	}

	#[test]
	fn a_center_point_draws_a_square_of_the_central_block() {
		let text = "function SpawnRegions() return { { name = 'C', points = { unemployed = { { position = 'center' }, { position = 'center' } } } } } end";
		let regions = read_spawn_regions(text, &NoFiles).unwrap().regions;
		let rules = rules(&regions, "", SpawnSwitches::FAITHFUL);
		let shares = draw_many(&rules, &request("C"), 4, 400);
		assert!(shares.len() > 100, "a random square each time");
		assert!(shares.keys().all(|&(x, y, level)| {
			(5000..5032).contains(&x) && (6000..6032).contains(&y) && level == 0
		}));
	}

	#[test]
	fn points_that_are_not_tables_or_lack_a_position_give_no_square() {
		let text = "function SpawnRegions() return { { name = 'B', points = { unemployed = { 'x', { posX = 1 } } } } } end";
		let regions = read_spawn_regions(text, &NoFiles).unwrap().regions;
		let rules = rules(&regions, "", SpawnSwitches::FAITHFUL);
		let chosen = choose_spawn(&rules, &request("B"), &mut WorldRng::from_seed(1));
		assert_eq!(chosen.source, SpawnSource::Nothing);
		assert!(all_distinct_points(&regions).is_empty());
	}
}
