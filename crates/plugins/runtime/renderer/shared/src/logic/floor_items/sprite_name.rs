//! The name of a floor item's picture among the sprites of its square: it carries everything the picture is made from, so the sprite library
//! keeps one picture per distinct item, place and turn, and a changed item is a new name.

use super::FloorItem;

/// Starts the name of every floor item picture.
pub const FLOOR_ITEM_PREFIX: &str = "floor_item:";
const SEPARATOR: char = ':';
/// Offsets and heights are kept in thousandths, the turn in tenths of a degree.
const THOUSANDTHS: f64 = 1000.0;
const TENTHS: f64 = 10.0;

/// The picture's name for an item (its square is not part of it: the picture is drawn in its square's frame).
pub fn floor_item_name(item: &FloorItem) -> String {
	format!(
		"{FLOOR_ITEM_PREFIX}{}{SEPARATOR}{}{SEPARATOR}{}{SEPARATOR}{}{SEPARATOR}{}",
		item.full_type,
		(item.offset.0 * THOUSANDTHS).round() as i32,
		(item.offset.1 * THOUSANDTHS).round() as i32,
		(item.height * THOUSANDTHS).round() as i32,
		(item.turn_degrees.rem_euclid(360.0) * TENTHS).round() as i32,
	)
}

/// The item a name stands for, on the square the caller gives; `None` for a name that is not a floor item's.
pub fn floor_item_from_name(
	name: &str,
	square: (i32, i32, i32),
) -> Option<FloorItem> {
	let rest = name.strip_prefix(FLOOR_ITEM_PREFIX)?;
	let mut parts = rest.split(SEPARATOR);
	let full_type = parts.next()?.to_owned();
	let mut number = |scale: f64| Some(f64::from(parts.next()?.parse::<i32>().ok()?) / scale);
	let (x, y, height, turn) =
		(number(THOUSANDTHS)?, number(THOUSANDTHS)?, number(THOUSANDTHS)?, number(TENTHS)?);
	Some(FloorItem {
		square,
		full_type,
		offset: (x, y),
		height,
		turn_degrees: turn,
		highlight: None,
	})
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn a_name_gives_back_the_item_to_the_precision_it_keeps() {
		let item = FloorItem {
			square: (1, 2, 0),
			full_type: "Base.Paperwork".to_owned(),
			offset: (0.7214, 0.679),
			height: 0.302,
			turn_degrees: 123.46,
			highlight: None,
		};
		let back =
			floor_item_from_name(&floor_item_name(&item), (1, 2, 0)).expect("a floor item name");
		assert_eq!(back.full_type, item.full_type);
		assert!((back.offset.0 - 0.721).abs() < 1e-9 && (back.offset.1 - 0.679).abs() < 1e-9);
		assert!((back.height - 0.302).abs() < 1e-9);
		assert!((back.turn_degrees - 123.5).abs() < 1e-9);
	}

	#[test]
	fn a_tile_name_is_no_floor_item() {
		assert!(floor_item_from_name("walls_exterior_house_01_1", (0, 0, 0)).is_none());
	}
}
