//! Where thunder clouds may go: the map and the players (spec weather WP21). The loop hands this to the storm when a storm stage starts.

/// A point in the units the clouds move in.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct CloudPoint {
	pub x: f32,
	pub y: f32,
}

/// The map's extent and the players' places, in cloud units.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ThunderWorld {
	/// The corners of the map: smallest x and y, largest x and y.
	pub map_min: CloudPoint,
	pub map_max: CloudPoint,
	/// Where each player is.
	pub players: Vec<CloudPoint>,
}

impl ThunderWorld {
	/// Half the map's diagonal.
	pub fn half_diagonal(&self) -> f32 {
		let width = self.map_max.x - self.map_min.x;
		let height = self.map_max.y - self.map_min.y;
		(width * width + height * height).sqrt() / 2.0
	}
}
