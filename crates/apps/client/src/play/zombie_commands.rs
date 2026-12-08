//! The commands a tester gives the zombies of a debug game: place one near the player, hit one by numbers, take them all away.
//!
//! One command a line, the words separated by spaces; a line that starts with `#` or is empty is skipped.
//!
//! ```text
//! place DX DY [facing=DEGREES] [outfit=NAME] [worn=TYPE[#R:G:B],...] [female] [health=H] [skin=0..3] [rot=1..3] [speed=sprinter|fast|shambler] [active] [noattack] [crawler]
//! hit WHICH [damage=D] [down]
//! clear
//! ```
//!
//! `place` puts a zombie `DX` squares east and `DY` squares south of the player (the default facing is toward the player; degrees count from east toward
//! south). A zombie placed is inert (it stands where it is put and notices nothing) unless it says `active`: then it wanders, notices the player by sight and
//! hearing, chases at its gait speed and attacks; `noattack` makes it close in and stay in contact with no attack; `crawler` makes it a crawler. `speed=` makes it a sprinter, a fast shambler or a shambler (the default is the Speed option's draw).
//! `worn=` dresses the zombie from a list of item types (`Base.Jumper_VNeck#0.6:0.1:0.1,Base.Jacket_Black`), put on in the order written, instead of from the
//! outfit's draws; `#R:G:B` gives a garment its tint (three numbers from 0 to 1), none leaves it untinted.
//! `hit` takes the zombie `WHICH` (0 is the first one placed, `all`, or `last`) and hits it with the damage number `D` (default 1); `down` has the
//! hit knock it down. `clear` takes every zombie away.

use pz_actors::looks::dressing::pinned::PinnedGarment;
use pz_zombie_testbed::types::debug_hit::DEFAULT_DAMAGE_NUMBER;
use pz_zombies::SpeedOption;

/// The outfit of a zombie that names none.
pub const DEFAULT_OUTFIT: &str = "Generic01";

/// Which placed zombies a hit goes to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target {
	/// The zombie at this place of the list, counted from the first one placed.
	Index(usize),
	Last,
	All,
}

/// A zombie to place, as the tester wrote it.
#[derive(Debug, Clone, PartialEq)]
pub struct PlaceSpec {
	/// East and south of the player, in squares.
	pub offset: (f64, f64),
	/// The way it faces in degrees; `None`: toward the player.
	pub facing_degrees: Option<f64>,
	pub outfit: String,
	/// The garments it wears instead of the outfit's draws; `None`: the outfit's draws.
	pub worn: Option<Vec<PinnedGarment>>,
	pub female: bool,
	pub health: Option<f32>,
	pub skin: Option<u8>,
	pub rot_stage: Option<u8>,
	/// The speed kind it is made as; `None`: the option's draw.
	pub speed: Option<SpeedOption>,
	/// Whether it wanders, notices and chases; off, it is inert.
	pub active: bool,
	/// Whether an active zombie attacks (the word `noattack` turns it off).
	pub attacks: bool,
	/// Whether the zombie is a crawler (the word `crawler`).
	pub crawler: bool,
}

/// One command.
#[derive(Debug, Clone, PartialEq)]
pub enum ZombieCommand {
	Place(PlaceSpec),
	Hit {
		target: Target,
		damage_number: f32,
		knocks_down: bool,
	},
	Clear,
}

/// The commands of a file's text, in order, and the lines that were not understood (each with a word on why).
pub fn parse_commands(text: &str) -> (Vec<ZombieCommand>, Vec<String>) {
	let mut commands = Vec::new();
	let mut problems = Vec::new();
	for line in
		text.lines().map(str::trim).filter(|line| !line.is_empty() && !line.starts_with('#'))
	{
		match parse_line(line) {
			Ok(command) => commands.push(command),
			Err(why) => problems.push(format!("{line}: {why}")),
		}
	}
	(commands, problems)
}

fn parse_line(line: &str) -> Result<ZombieCommand, String> {
	let mut words = line.split_whitespace();
	match words.next() {
		Some("place") => parse_place(words.collect()),
		Some("hit") => parse_hit(words.collect()),
		Some("clear") => Ok(ZombieCommand::Clear),
		Some(other) => Err(format!("no command {other}")),
		None => Err("empty".to_owned()),
	}
}

fn number<T: std::str::FromStr>(
	name: &str,
	text: &str,
) -> Result<T, String> {
	text.parse().map_err(|_| format!("{name} is not a number: {text}"))
}

fn parse_place(words: Vec<&str>) -> Result<ZombieCommand, String> {
	let [dx, dy, options @ ..] = words.as_slice() else {
		return Err("place needs DX and DY".to_owned());
	};
	let mut spec = PlaceSpec {
		offset: (number("DX", dx)?, number("DY", dy)?),
		facing_degrees: None,
		outfit: DEFAULT_OUTFIT.to_owned(),
		worn: None,
		female: false,
		health: None,
		skin: None,
		rot_stage: None,
		speed: None,
		active: false,
		attacks: true,
		crawler: false,
	};
	for option in options {
		match option.split_once('=') {
			Some(("facing", value)) => spec.facing_degrees = Some(number("facing", value)?),
			Some(("outfit", value)) => spec.outfit = value.to_owned(),
			// pzr:ext D1560 the place command can pin the zombie's garments (`worn=`) instead of the outfit's draws
			Some(("worn", value)) => spec.worn = Some(pinned_garments(value)?),
			Some(("health", value)) => spec.health = Some(number("health", value)?),
			Some(("skin", value)) => spec.skin = Some(number("skin", value)?),
			Some(("rot", value)) => spec.rot_stage = Some(number("rot", value)?),
			Some(("speed", value)) => spec.speed = Some(speed_kind(value)?),
			None if *option == "female" => spec.female = true,
			None if *option == "active" => spec.active = true,
			None if *option == "noattack" => spec.attacks = false,
			None if *option == "crawler" => spec.crawler = true,
			_ => return Err(format!("no option {option}")),
		}
	}
	Ok(ZombieCommand::Place(spec))
}

/// The garments of a `worn=` list: item types separated by commas, each with an optional `#R:G:B` tint.
fn pinned_garments(list: &str) -> Result<Vec<PinnedGarment>, String> {
	list.split(',').filter(|entry| !entry.is_empty()).map(pinned_garment).collect()
}

fn pinned_garment(entry: &str) -> Result<PinnedGarment, String> {
	let (item_type, tint) = match entry.split_once('#') {
		Some((item_type, tint)) => (item_type, Some(tint_factors(tint)?)),
		None => (entry, None),
	};
	Ok(PinnedGarment {
		item_type: item_type.to_owned(),
		tint,
	})
}

fn tint_factors(text: &str) -> Result<[f32; 3], String> {
	let factors: Vec<f32> =
		text.split(':').map(|factor| number("a tint factor", factor)).collect::<Result<_, _>>()?;
	<[f32; 3]>::try_from(factors).map_err(|_| format!("a tint is R:G:B: {text}"))
}

fn speed_kind(word: &str) -> Result<SpeedOption, String> {
	match word {
		"sprinter" => Ok(SpeedOption::Sprinters),
		"fast" => Ok(SpeedOption::FastShamblers),
		"shambler" => Ok(SpeedOption::Shamblers),
		other => Err(format!("speed is sprinter, fast or shambler: {other}")),
	}
}

fn parse_hit(words: Vec<&str>) -> Result<ZombieCommand, String> {
	let [which, options @ ..] = words.as_slice() else {
		return Err("hit needs WHICH".to_owned());
	};
	let target = match *which {
		"all" => Target::All,
		"last" => Target::Last,
		index => Target::Index(number("WHICH", index)?),
	};
	let mut damage_number = DEFAULT_DAMAGE_NUMBER;
	let mut knocks_down = false;
	for option in options {
		match option.split_once('=') {
			Some(("damage", value)) => damage_number = number("damage", value)?,
			None if *option == "down" => knocks_down = true,
			_ => return Err(format!("no option {option}")),
		}
	}
	Ok(ZombieCommand::Hit {
		target,
		damage_number,
		knocks_down,
	})
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn a_place_line_has_an_offset_and_options() {
		let (commands, problems) =
			parse_commands("place 2 -1.5 facing=90 outfit=Police female health=2.5 skin=3 rot=2");
		assert!(problems.is_empty(), "{problems:?}");
		assert_eq!(
			commands,
			[ZombieCommand::Place(PlaceSpec {
				offset: (2.0, -1.5),
				facing_degrees: Some(90.0),
				outfit: "Police".to_owned(),
				worn: None,
				female: true,
				health: Some(2.5),
				skin: Some(3),
				rot_stage: Some(2),
				speed: None,
				active: false,
				attacks: true,
				crawler: false,
			})]
		);
	}

	#[test]
	fn a_bare_place_line_takes_the_defaults() {
		let (commands, _) = parse_commands("place 3 0");
		let [ZombieCommand::Place(spec)] = commands.as_slice() else {
			panic!("one place command");
		};
		assert_eq!(spec.outfit, DEFAULT_OUTFIT);
		assert!(spec.facing_degrees.is_none() && spec.health.is_none() && !spec.female);
	}

	#[test]
	fn a_place_line_can_make_the_zombie_active_and_name_its_speed() {
		let (commands, problems) =
			parse_commands("place 7 0 active speed=fast\nplace 1 1 speed=slow");
		assert_eq!(problems.len(), 1, "{problems:?}");
		let [ZombieCommand::Place(spec)] = commands.as_slice() else {
			panic!("one place command");
		};
		assert!(spec.active && spec.attacks && spec.speed == Some(SpeedOption::FastShamblers));
	}

	#[test]
	fn a_worn_list_names_item_types_with_optional_tints_and_a_bad_tint_is_a_problem() {
		let (commands, problems) =
			parse_commands("place 2 0 worn=Base.Jumper_VNeck#0.6:0.1:0.1,Base.Jacket_Black");
		assert!(problems.is_empty(), "{problems:?}");
		let [ZombieCommand::Place(spec)] = commands.as_slice() else {
			panic!("one place command");
		};
		let worn = spec.worn.as_deref().expect("a worn list");
		assert_eq!(worn.len(), 2);
		assert_eq!((worn[0].item_type.as_str(), worn[0].tint), ("Base.Jumper_VNeck", Some([0.6, 0.1, 0.1])));
		assert_eq!((worn[1].item_type.as_str(), worn[1].tint), ("Base.Jacket_Black", None));
		let (_, problems) = parse_commands("place 2 0 worn=Base.Jumper_VNeck#0.6:0.1");
		assert_eq!(problems.len(), 1, "{problems:?}");
	}

	#[test]
	fn a_place_line_can_make_the_zombie_a_crawler() {
		let (commands, problems) = parse_commands("place 1 0 crawler");
		assert!(problems.is_empty(), "{problems:?}");
		let [ZombieCommand::Place(spec)] = commands.as_slice() else {
			panic!("one place command");
		};
		assert!(spec.crawler);
	}

	#[test]
	fn the_word_noattack_makes_an_active_zombie_peaceful() {
		let (commands, problems) = parse_commands("place 7 0 active noattack");
		assert!(problems.is_empty(), "{problems:?}");
		let [ZombieCommand::Place(spec)] = commands.as_slice() else {
			panic!("one place command");
		};
		assert!(spec.active && !spec.attacks);
	}

	#[test]
	fn hit_and_clear_lines() {
		let (commands, problems) =
			parse_commands("# a comment\n\nhit 0 damage=2 down\nhit all\nhit last\nclear\n");
		assert!(problems.is_empty());
		assert_eq!(
			commands,
			[
				ZombieCommand::Hit {
					target: Target::Index(0),
					damage_number: 2.0,
					knocks_down: true
				},
				ZombieCommand::Hit {
					target: Target::All,
					damage_number: DEFAULT_DAMAGE_NUMBER,
					knocks_down: false
				},
				ZombieCommand::Hit {
					target: Target::Last,
					damage_number: DEFAULT_DAMAGE_NUMBER,
					knocks_down: false
				},
				ZombieCommand::Clear,
			]
		);
	}

	#[test]
	fn lines_that_are_not_understood_are_reported_and_skipped() {
		let (commands, problems) =
			parse_commands("place 1\nfly 3 4\nhit x\nplace 1 1 color=red\nclear");
		assert_eq!(commands, [ZombieCommand::Clear]);
		assert_eq!(problems.len(), 4, "{problems:?}");
	}
}
