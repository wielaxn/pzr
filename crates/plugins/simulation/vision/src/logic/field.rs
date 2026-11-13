//! What one viewer can see on one level: the could-see and can-see flags of an area of squares (spec `spec/render/vision.md`
//! V5 to V7).
//!
//! **Could see** is the line rule alone ([`crate::logic::line`]); it does not depend on the facing. **Can see** is could-see and inside
//! the field of view ([`crate::logic::cone`]); it implies could-see. The viewer's own square has both.

use pz_world::{Level, SquareArea, SquarePos};

use crate::logic::block::SightBlock;
use crate::logic::cone::ViewShape;
use crate::logic::line::{LineOptions, line_between_levels};
use crate::logic::tunables::ConeTunables;
use crate::logic::viewer::ViewerState;

const COULD_SEE: u8 = 1;
const CAN_SEE: u8 = 2;

/// The flags of the squares of an area on one level.
#[derive(Debug, Clone)]
pub struct SightField {
	area: SquareArea,
	level: Level,
	flags: Vec<u8>,
}

impl SightField {
	/// A field in which no square is seen.
	pub fn blind(
		area: SquareArea,
		level: Level,
	) -> SightField {
		let width = (area.high.0 - area.low.0).max(0) as usize;
		let height = (area.high.1 - area.low.1).max(0) as usize;
		SightField {
			area,
			level,
			flags: vec![0; width * height],
		}
	}

	/// The area the field covers.
	pub fn area(&self) -> SquareArea {
		self.area
	}

	/// The level the field is for.
	pub fn level(&self) -> Level {
		self.level
	}

	/// Whether a line from the viewer to the square is clear (false outside the area).
	pub fn could_see(
		&self,
		x: i32,
		y: i32,
	) -> bool {
		self.flag(x, y, COULD_SEE)
	}

	/// Whether the square is could-see and inside the field of view (false outside the area).
	pub fn can_see(
		&self,
		x: i32,
		y: i32,
	) -> bool {
		self.flag(x, y, CAN_SEE)
	}

	/// The could-see squares, row by row.
	pub fn could_see_squares(&self) -> impl Iterator<Item = SquarePos> + '_ {
		self.squares_with(COULD_SEE)
	}

	/// The can-see squares, row by row.
	pub fn can_see_squares(&self) -> impl Iterator<Item = SquarePos> + '_ {
		self.squares_with(CAN_SEE)
	}

	/// Marks a square could-see.
	pub fn set_could_see(
		&mut self,
		x: i32,
		y: i32,
	) {
		self.add_flag(x, y, COULD_SEE);
	}

	/// Marks every could-see square that is in view as can-see, and the viewer's own square, which is always both (V7).
	pub fn apply_view(
		&mut self,
		viewer: &ViewerState,
		shape: &ViewShape,
		tunables: &ConeTunables,
	) {
		let own = viewer.square();
		if own.z == self.level {
			self.add_flag(own.x, own.y, COULD_SEE | CAN_SEE);
		}
		let in_view: Vec<(i32, i32)> = self
			.could_see_squares()
			.filter(|square| shape.contains_centre_of(square.x, square.y, tunables))
			.map(|square| (square.x, square.y))
			.collect();
		for (x, y) in in_view {
			self.add_flag(x, y, CAN_SEE);
		}
	}

	/// Marks every square of the area seen: the view of a dead player or a reanimated corpse (V20).
	pub fn see_everything(&mut self) {
		self.flags.fill(COULD_SEE | CAN_SEE);
	}

	fn slot(
		&self,
		x: i32,
		y: i32,
	) -> Option<usize> {
		if !self.area.contains(x, y) {
			return None;
		}
		let width = (self.area.high.0 - self.area.low.0) as usize;
		Some((y - self.area.low.1) as usize * width + (x - self.area.low.0) as usize)
	}

	fn flag(
		&self,
		x: i32,
		y: i32,
		bit: u8,
	) -> bool {
		self.slot(x, y).is_some_and(|slot| self.flags[slot] & bit != 0)
	}

	fn add_flag(
		&mut self,
		x: i32,
		y: i32,
		bits: u8,
	) {
		if let Some(slot) = self.slot(x, y) {
			self.flags[slot] |= bits;
		}
	}

	fn squares_with(
		&self,
		bit: u8,
	) -> impl Iterator<Item = SquarePos> + '_ {
		let width = (self.area.high.0 - self.area.low.0).max(0) as usize;
		self.flags.iter().enumerate().filter(move |(_, flags)| **flags & bit != 0).map(
			move |(slot, _)| {
				SquarePos::new(
					self.area.low.0 + (slot % width) as i32,
					self.area.low.1 + (slot / width) as i32,
					self.level,
				)
			},
		)
	}
}

/// The could-see flags of every square of `area` on the viewer's level: for each square that exists, a clear line to the
/// viewer's square (V5, V12). The viewer's own square is always could-see.
pub fn could_see_field(
	block: &SightBlock,
	viewer: SquarePos,
	area: SquareArea,
	options: LineOptions,
) -> SightField {
	could_see_field_on(block, viewer, viewer.z, area, options)
}

/// The could-see flags of every square of `area` on `level`, which is the viewer's level or one next to it (V35): for each square that exists, a
/// clear line to the viewer's square. On the viewer's own level his square is could-see; on another a square is could-see only by its line.
pub fn could_see_field_on(
	block: &SightBlock,
	viewer: SquarePos,
	level: Level,
	area: SquareArea,
	options: LineOptions,
) -> SightField {
	let mut field = SightField::blind(area, level);
	for y in area.low.1..area.high.1 {
		for x in area.low.0..area.high.0 {
			let target = SquarePos::new(x, y, level);
			if block.square(target).is_none() {
				continue;
			}
			if !line_between_levels(block, target, viewer, options).is_blocked() {
				field.set_could_see(x, y);
			}
		}
	}
	if level == viewer.z {
		field.set_could_see(viewer.x, viewer.y);
	}
	field
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::logic::cone::ConeState;
	use crate::logic::objects::SightSquare;
	use crate::logic::tunables::VisionTunables;
	use pz_core::LocalPlayerId;
	use pz_world::SquareFlags;

	const AREA: ((i32, i32), (i32, i32)) = ((0, 0), (21, 21));

	/// An open field of 21 by 21 squares with a solid square at each of the given places.
	fn field_block(solid: &[(i32, i32)]) -> SightBlock {
		let mut block = SightBlock::empty(SquareArea::new(AREA.0, AREA.1), 0..=0);
		for y in 0..21 {
			for x in 0..21 {
				let flags = if solid.contains(&(x, y)) {
					SquareFlags::SOLID
				} else {
					SquareFlags::NONE
				};
				block.insert(SightSquare::new(SquarePos::new(x, y, 0), flags, Vec::new()));
			}
		}
		block
	}

	fn viewer_at(
		x: i32,
		y: i32,
	) -> ViewerState {
		ViewerState::on_foot(LocalPlayerId::FIRST, SquarePos::new(x, y, 0))
	}

	#[test]
	fn v5_an_open_field_is_all_could_see_and_a_solid_square_hides_the_squares_behind_it() {
		let block = field_block(&[(10, 6)]);
		let viewer = viewer_at(10, 10);
		let field = could_see_field(&block, viewer.square(), block.area(), LineOptions::default());
		assert!(field.could_see(10, 10) && field.could_see(3, 17) && field.could_see(14, 9));
		// The solid square itself, and the squares straight behind it (north of it).
		assert!(!field.could_see(10, 6));
		assert!(!field.could_see(10, 3));
		// A square off to the side of the shadow is seen.
		assert!(field.could_see(13, 3));
		assert_eq!(field.could_see_squares().count(), 21 * 21 - 1 - shadow_size(&field));
	}

	/// The squares in the shadow other than the solid one, counted from the field itself.
	fn shadow_size(field: &SightField) -> usize {
		(0..21)
			.flat_map(|y| (0..21).map(move |x| (x, y)))
			.filter(|&(x, y)| !field.could_see(x, y) && (x, y) != (10, 6))
			.count()
	}

	#[test]
	fn v5_squares_that_do_not_exist_are_not_could_see_and_outside_the_area_nothing_is() {
		let mut block = field_block(&[]);
		block.insert(SightSquare::new(SquarePos::new(3, 3, 1), SquareFlags::NONE, Vec::new()));
		let viewer = viewer_at(10, 10);
		let field = could_see_field(&block, viewer.square(), block.area(), LineOptions::default());
		assert!(!field.could_see(-1, 10) && !field.could_see(40, 40));
		assert_eq!(field.level(), 0);
	}

	#[test]
	fn v6_can_see_is_could_see_inside_the_cone_or_the_circle_and_the_own_square_always() {
		let block = field_block(&[]);
		let mut viewer = viewer_at(10, 10);
		viewer.look = crate::logic::viewer::LookDirection::EAST;
		let tunables = VisionTunables::default();
		let mut cone = ConeState::at_start();
		cone.settle(&viewer, &tunables.cone);
		let shape = ViewShape::of(&viewer, &cone, &tunables);
		let mut field =
			could_see_field(&block, viewer.square(), block.area(), LineOptions::default());
		field.apply_view(&viewer, &shape, &tunables.cone);
		assert!(field.can_see(10, 10));
		assert!(field.can_see(18, 10), "straight ahead");
		assert!(field.can_see(8, 10), "behind but inside the circle");
		assert!(!field.can_see(1, 10), "behind and far");
		assert!(field.could_see(1, 10), "could see does not depend on the facing");
		assert!(field.can_see_squares().all(|square| field.could_see(square.x, square.y)));
	}

	#[test]
	fn v20_a_viewer_who_sees_everything_has_every_square_flagged() {
		let mut field = SightField::blind(SquareArea::new((0, 0), (3, 3)), 0);
		field.see_everything();
		assert_eq!(field.can_see_squares().count(), 9);
	}
}
