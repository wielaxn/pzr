//! Who is looking: the plain state of a viewer that the vision rules read (spec `spec/render/vision.md` V16 to V19, V20).
//!
//! The simulation fills a [`ViewerState`] from the character each update; nothing here reads the character itself, so the
//! rules can be run on invented viewers. Every viewer belongs to a local player ([`LocalPlayerId`]).

use pz_core::LocalPlayerId;
use pz_world::{Level, SquarePos};

/// The direction a character looks, as a unit vector on the map: north is minus y, east is plus x (V19).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LookDirection {
	pub x: f64,
	pub y: f64,
}

impl LookDirection {
	pub const NORTH: LookDirection = LookDirection {
		x: 0.0,
		y: -1.0,
	};
	pub const EAST: LookDirection = LookDirection {
		x: 1.0,
		y: 0.0,
	};
	pub const SOUTH: LookDirection = LookDirection {
		x: 0.0,
		y: 1.0,
	};
	pub const WEST: LookDirection = LookDirection {
		x: -1.0,
		y: 0.0,
	};

	/// A direction by compass angle in degrees: 0 north, 90 east, 180 south, clockwise as seen on the map.
	pub fn from_compass_degrees(degrees: f64) -> LookDirection {
		let radians = degrees.to_radians();
		LookDirection {
			x: radians.sin(),
			y: -radians.cos(),
		}
	}

	/// A direction by its angle on the map in degrees: 0 east, 90 south (the angle of the vector `(x, y)`, as `atan2(y, x)`).
	pub fn from_world_degrees(degrees: f64) -> LookDirection {
		let radians = degrees.to_radians();
		LookDirection {
			x: radians.cos(),
			y: radians.sin(),
		}
	}

	/// The angle of the direction on the map in degrees: 0 east, 90 south, from -180 up to 180.
	pub fn world_degrees(self) -> f64 {
		self.y.atan2(self.x).to_degrees()
	}

	/// The same direction turned half way round.
	pub fn reversed(self) -> LookDirection {
		LookDirection {
			x: -self.x,
			y: -self.y,
		}
	}
}

/// A character's position on the map in squares: the centre of square (10, 20) is (10.5, 20.5).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ViewPoint {
	pub x: f64,
	pub y: f64,
}

impl ViewPoint {
	/// The square the point is in.
	pub fn square(
		self,
		level: Level,
	) -> SquarePos {
		SquarePos::new(self.x.floor() as i32, self.y.floor() as i32, level)
	}
}

/// The traits that change what a character sees or hears (V16, V18).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ViewerTraits {
	pub eagle_eyed: bool,
	pub night_vision: bool,
	pub keen_hearing: bool,
	pub hard_of_hearing: bool,
	pub deaf: bool,
}

/// What the worn items do to sight and hearing (V16, V18).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WornGear {
	/// One over the product of the worn items' vision modifiers: below 1 for glasses, masks and helmets that narrow sight.
	pub vision_factor: f64,
	/// The hearing factor of the worn items (earmuffs and similar make it shorter than 1).
	pub hearing_factor: f64,
}

impl Default for WornGear {
	fn default() -> WornGear {
		WornGear {
			vision_factor: 1.0,
			hearing_factor: 1.0,
		}
	}
}

/// A character seated in a vehicle (V16, V19).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct VehicleSeat {
	pub is_driver: bool,
	pub headlights_on: bool,
	pub reversing: bool,
}

/// Everything the vision rules read about one viewer in one update.
#[derive(Debug, Clone, PartialEq)]
pub struct ViewerState {
	pub player: LocalPlayerId,
	pub position: ViewPoint,
	pub level: Level,
	/// Where the character looks (the body direction with the upper body's twist when aiming or looking round).
	pub look: LookDirection,
	/// True while the character aims or looks round, which stops the driver's look flipping when reversing.
	pub aiming_or_looking: bool,
	/// The tiredness stat, 0 to 1.
	pub tiredness: f64,
	/// The intoxication stat, 0 to 100.
	pub intoxication: f64,
	/// The drunk moodle level, 0 to 4.
	pub drunk_level: u8,
	/// The panic moodle level, 0 to 4.
	pub panic_level: u8,
	pub traits: ViewerTraits,
	pub worn: WornGear,
	pub vehicle: Option<VehicleSeat>,
	/// Ghost mode: the character sets no explored marks on the server (V20).
	pub ghost: bool,
	/// A dead player or a reanimated corpse's view, or a debug "see all": every square is seen (V20).
	pub sees_everything: bool,
	/// The climate's share of daylight, 0 to 1 (V16).
	pub daylight_share: f64,
	/// The climate's share of night, 0 to 1 (V16).
	pub night_share: f64,
	/// Whether the viewer's square is in a room (V16, darkness term).
	pub in_room: bool,
	/// The light of the viewer's own square, 0 to 1. Passed in by the caller: `pz-vision` does not depend on `pz-light` (V16).
	pub brightness_here: f64,
	/// The light of the square in front of the viewer, 0 to 1.
	pub brightness_ahead: f64,
}

impl ViewerState {
	/// A healthy character on foot at the centre of a square, looking north, in full daylight and full light.
	pub fn on_foot(
		player: LocalPlayerId,
		square: SquarePos,
	) -> ViewerState {
		ViewerState {
			player,
			position: ViewPoint {
				x: f64::from(square.x) + 0.5,
				y: f64::from(square.y) + 0.5,
			},
			level: square.z,
			look: LookDirection::NORTH,
			aiming_or_looking: false,
			tiredness: 0.0,
			intoxication: 0.0,
			drunk_level: 0,
			panic_level: 0,
			traits: ViewerTraits::default(),
			worn: WornGear::default(),
			vehicle: None,
			ghost: false,
			sees_everything: false,
			daylight_share: 1.0,
			night_share: 0.0,
			in_room: false,
			brightness_here: 1.0,
			brightness_ahead: 1.0,
		}
	}

	/// The square the viewer stands on.
	pub fn square(&self) -> SquarePos {
		self.position.square(self.level)
	}

	/// The direction the cone is centred on: the look direction, turned half way round when the driver of a vehicle reverses
	/// without aiming or looking (V19).
	pub fn cone_axis(&self) -> LookDirection {
		match self.vehicle {
			Some(seat) if seat.is_driver && seat.reversing && !self.aiming_or_looking => {
				self.look.reversed()
			}
			_ => self.look,
		}
	}

	/// Whether the viewer sets the explored mark of rooms it sees on the server (V20: ghost mode players do not).
	pub fn sets_explored_marks(&self) -> bool {
		!self.ghost
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	fn viewer() -> ViewerState {
		ViewerState::on_foot(LocalPlayerId::FIRST, SquarePos::new(10, 20, 0))
	}

	#[test]
	fn the_square_of_a_position_rounds_down_also_for_negative_coordinates() {
		let point = ViewPoint {
			x: -0.25,
			y: 3.99,
		};
		assert_eq!(point.square(1), SquarePos::new(-1, 3, 1));
		assert_eq!(viewer().square(), SquarePos::new(10, 20, 0));
	}

	#[test]
	fn v19_a_driver_who_reverses_looks_backwards_unless_aiming_or_looking() {
		let mut driver = viewer();
		driver.vehicle = Some(VehicleSeat {
			is_driver: true,
			reversing: true,
			headlights_on: false,
		});
		assert_eq!(driver.cone_axis(), LookDirection::SOUTH);
		driver.aiming_or_looking = true;
		assert_eq!(driver.cone_axis(), LookDirection::NORTH);
		let mut passenger = viewer();
		passenger.vehicle = Some(VehicleSeat {
			is_driver: false,
			reversing: true,
			headlights_on: false,
		});
		assert_eq!(passenger.cone_axis(), LookDirection::NORTH);
	}

	#[test]
	fn world_degrees_are_the_angle_of_the_vector_and_round_trip() {
		let south = LookDirection::from_world_degrees(90.0);
		assert!(south.x.abs() < 1e-12 && (south.y - 1.0).abs() < 1e-12);
		for degrees in [-170.0, -90.0, 0.0, 33.3, 179.0] {
			assert!(
				(LookDirection::from_world_degrees(degrees).world_degrees() - degrees).abs() < 1e-9
			);
		}
	}

	#[test]
	fn compass_degrees_point_the_way_the_map_is_drawn() {
		let east = LookDirection::from_compass_degrees(90.0);
		assert!((east.x - 1.0).abs() < 1e-12 && east.y.abs() < 1e-12);
		let south = LookDirection::from_compass_degrees(180.0);
		assert!(south.x.abs() < 1e-12 && (south.y - 1.0).abs() < 1e-12);
	}

	#[test]
	fn v20_ghost_players_set_no_explored_marks() {
		let mut ghost = viewer();
		assert!(ghost.sets_explored_marks());
		ghost.ghost = true;
		assert!(!ghost.sets_explored_marks());
	}
}
