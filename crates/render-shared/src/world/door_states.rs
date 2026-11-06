//! Which doors of the map are open (spec `spec/render/objects.md` D4 to D8). The map holds every door closed; the stock opens some interior
//! doors when a house is first seen, differently in every run. A picture that wants the stock's doors of a given run reads them from a
//! listing of that run; the building rule that makes them (D6, D7) belongs to the world builder, not here.

use std::collections::HashSet;

use super::cutaway::Place;

/// D4: an open door shows the picture this many places after the placed one in its sheet.
const OPEN_PICTURE_STEP: u32 = 2;

/// The doors of a run that are open, from its listing: one door per line, tab separated `x y z placed_sprite listed_sprite open` (what
/// `tests/oracle/render/check_door_open.py --states RUN` prints, `open` 1 or 0). Lines that do not read are skipped.
pub fn open_doors_from_listing(text: &str) -> HashSet<Place> {
	text.lines().filter_map(open_door_of_line).collect()
}

fn open_door_of_line(line: &str) -> Option<Place> {
	let mut fields = line.split('\t');
	let mut number = || fields.next()?.trim().parse::<i32>().ok();
	let place = (number()?, number()?, number()?);
	let open = fields.nth(2)?.trim() == "1";
	open.then_some(place)
}

/// D4: the name of the open picture of a closed door sprite (`fixtures_doors_01_0` shows `fixtures_doors_01_2`).
pub fn open_picture_of(closed: &str) -> Option<String> {
	let (sheet, number) = closed.rsplit_once('_')?;
	let number: u32 = number.parse().ok()?;
	Some(format!("{sheet}_{}", number + OPEN_PICTURE_STEP))
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn only_the_doors_listed_open_are_open() {
		let text = "10653\t9393\t0\tfixtures_doors_01_4\tfixtures_doors_01_6\t1\n\
			10654\t9375\t0\tfixtures_doors_01_4\tfixtures_doors_01_4\t0\n\
			not a door\n";
		let open = open_doors_from_listing(text);
		assert_eq!(open.len(), 1);
		assert!(open.contains(&(10653, 9393, 0)));
	}

	#[test]
	fn the_open_picture_is_two_places_after_the_closed_one() {
		assert_eq!(
			open_picture_of("fixtures_doors_01_4").as_deref(),
			Some("fixtures_doors_01_6")
		);
		assert_eq!(
			open_picture_of("fixtures_doors_02_13").as_deref(),
			Some("fixtures_doors_02_15")
		);
		assert_eq!(open_picture_of("nonumber"), None);
	}
}
