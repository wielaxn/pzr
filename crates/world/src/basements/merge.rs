//! The buildings a placed stamp makes (spec map-extras.md B7, B9): its rooms with the placement's lowest level
//! added to their levels, and their rectangles moved to the placement's corner.

use pz_data_maps::basements::Placement;
use pz_data_maps::basements::save::{SavedBuilding, SavedRoom};
use pz_data_maps::basements::stamp::Stamp;

/// A building of a placed stamp, in the form the placement file saves it.
pub type StampBuilding = SavedBuilding;

/// B7: each building of the stamp, placed. Rooms keep the stamp's building order; levels and positions that do
/// not fit the saved fields (a level beyond one signed byte, a position outside 0 to 65535) are cut to them.
pub fn building_of_placement(stamp: &Stamp, placement: &Placement) -> Vec<StampBuilding> {
	stamp
		.buildings
		.iter()
		.map(|members| StampBuilding {
			rooms: members
				.iter()
				.filter_map(|&number| stamp.rooms.get(usize::try_from(number).ok()?))
				.map(|room| SavedRoom {
					name: room.name.clone(),
					level: (room.level.saturating_add(placement.z))
						.clamp(i32::from(i8::MIN), i32::from(i8::MAX))
						as i8,
					rects: room
						.rects
						.iter()
						.map(|rect| {
							(
								to_u16(rect.x.saturating_add(placement.x)),
								to_u16(rect.y.saturating_add(placement.y)),
								to_u16(rect.width),
								to_u16(rect.height),
							)
						})
						.collect(),
				})
				.collect(),
		})
		.collect()
}

fn to_u16(number: i32) -> u16 {
	number.clamp(0, i32::from(u16::MAX)) as u16
}

#[cfg(test)]
mod tests {
	use super::*;
	use pz_data_maps::header::{RoomRecord, SquareRect};

	fn stamp() -> Stamp {
		let room = |name: &str, level, rect: (i32, i32, i32, i32)| RoomRecord {
			name: name.to_owned(),
			level,
			rects: vec![SquareRect {
				x: rect.0,
				y: rect.1,
				width: rect.2,
				height: rect.3,
			}],
			meta_objects: Vec::new(),
		};
		Stamp {
			tiles: Vec::new(),
			width_chunks: 1,
			height_chunks: 1,
			levels: 2,
			rooms: vec![room("a", 0, (4, 0, 4, 8)), room("b", 1, (0, 0, 4, 4))],
			buildings: vec![vec![0, 1], vec![1, 9, -1]],
			squares: Vec::new(),
		}
	}

	#[test]
	fn rooms_are_moved_to_the_corner_and_raised_to_the_lowest_level() {
		let placement = Placement {
			x: 13605,
			y: 4788,
			z: -2,
			width: 8,
			height: 8,
			name: "x".into(),
		};
		let made = building_of_placement(&stamp(), &placement);
		assert_eq!(made.len(), 2);
		assert_eq!(
			made[0].rooms[0],
			SavedRoom {
				name: "a".into(),
				level: -2,
				rects: vec![(13609, 4788, 4, 8)]
			}
		);
		assert_eq!(made[0].rooms[1].level, -1);
		assert_eq!(
			made[1].rooms.len(),
			1,
			"room numbers outside the list are skipped"
		);
	}

	#[test]
	fn positions_and_levels_outside_the_saved_fields_are_cut() {
		let placement = Placement {
			x: -50,
			y: 70_000,
			z: 300,
			width: 1,
			height: 1,
			name: "x".into(),
		};
		let made = building_of_placement(&stamp(), &placement);
		assert_eq!(made[0].rooms[0].rects[0].0, 0);
		assert_eq!(made[0].rooms[0].rects[0].1, 65_535);
		assert_eq!(made[0].rooms[0].level, 127);
	}
}
