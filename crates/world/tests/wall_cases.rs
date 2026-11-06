//! The measured wall cases (`tests/oracle/vision/walls_cases.tsv`, spec `spec/render/vision.md` V31): for each combination of
//! tile objects on one square, does the north (west) edge of the square block sight, as the game's could-see flags said?
//!
//! The flag-level cases name the edge flags of each object (`collideN,cutN`), `+` joins objects, `-` is an object with no flags.

use std::path::Path;

use pz_data_tiles::Sprite;
use pz_world::objects::ObjectKind;
use pz_world::{SpriteFacts, SquareFlags};

fn objects_of(column: &str) -> Vec<Vec<&str>> {
	column
		.split('+')
		.map(|object| {
			if object == "-" {
				Vec::new()
			} else {
				object.split(',').collect()
			}
		})
		.collect()
}

fn flags_of(objects: &[Vec<&str>]) -> SquareFlags {
	SquareFlags::of_objects(objects.iter().enumerate().map(|(index, flags)| {
		let mut sprite = Sprite::for_tile(&format!("case_{index}"), 1);
		for flag in flags {
			sprite.set_flag(flag);
		}
		(SpriteFacts::of_sprite(&sprite), ObjectKind::Plain)
	}))
}

fn cases() -> String {
	let path =
		Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/oracle/vision/walls_cases.tsv");
	std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

#[test]
fn every_measured_wall_case_gives_the_games_verdict_in_any_object_order() {
	let mut checked = 0;
	for line in cases()
		.lines()
		.filter(|line| !line.starts_with('#') && !line.is_empty())
	{
		let columns: Vec<&str> = line.split('\t').collect();
		let (name, axis, objects, verdict) = (columns[0], columns[1], columns[2], columns[3]);
		let bit = if axis == "N" {
			SquareFlags::NORTH_WALL
		} else {
			SquareFlags::WEST_WALL
		};
		let expected = verdict == "blocks";
		let mut objects = objects_of(objects);
		for _ in 0..objects.len() {
			assert_eq!(
				flags_of(&objects).has(bit),
				expected,
				"case {name}, objects {objects:?}"
			);
			objects.rotate_left(1);
		}
		objects.reverse();
		assert_eq!(
			flags_of(&objects).has(bit),
			expected,
			"case {name} reversed"
		);
		checked += 1;
	}
	assert!(checked >= 50, "only {checked} cases read");
}
