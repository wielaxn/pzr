//! The client's (and single player's) flags for one viewer: could-see and can-see over the squares round the viewer (spec
//! `spec/sim/vision.md` S1, `spec/render/vision.md` V5 to V20).
//!
//! The cone, the shape and the seen memory around this rule are systems of the vision plugin; render only draws from the field they
//! leave on the viewer.

use pz_world::{SquareArea, WorldView};

use crate::logic::block::SightBlock;
use crate::logic::cone::ViewShape;
use crate::logic::field::{SightField, could_see_field};
use crate::logic::line::LineOptions;
use crate::logic::tunables::ConeTunables;
use crate::logic::viewer::ViewerState;

/// Squares round the viewer that the client computes flags for: the oracle's listings cover 14 squares each way (29 by 29).
pub const DEFAULT_VIEW_RADIUS_SQUARES: i32 = 14;

/// The flags of the squares within `radius` of the viewer on its level, for the viewer's field of view this update. A viewer that
/// sees everything has every square of the area could-see and can-see.
pub fn view_field(
	world: &dyn WorldView,
	viewer: &ViewerState,
	shape: &ViewShape,
	cone: &ConeTunables,
	radius: i32,
) -> SightField {
	let square = viewer.square();
	let area = SquareArea::around(square.x, square.y, radius);
	if viewer.sees_everything {
		let mut everything = SightField::blind(area, square.z);
		everything.see_everything();
		return everything;
	}
	let block = SightBlock::read(world, area, square.z..=square.z);
	let mut field = could_see_field(&block, square, area, LineOptions::default());
	field.apply_view(viewer, shape, cone);
	field
}
