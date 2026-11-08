//! The passes of a level: ordinary objects, then the late pass of furniture, windows, doors and curtains (spec
//! `spec/render/objects.md` T1, T2, `draw-order.md` O1).

use pz_world::ObjectKind;

/// The pass that paints an object.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum DrawPass {
	/// Depth-tested and depth-writing, in square order.
	Ordinary,
	/// After the ordinary objects of the level, tested against their depth, writing none, so two sprites of the pass cover
	/// each other by order: chunk by chunk, inside a chunk by square row then column, a square's sprites in list order.
	Late,
	/// Furniture or another translucent tile under the look-only rule `translucent_objects_are_ordinary`: painted in square order like an
	/// ordinary object, unless it meets another late sprite of another square, when it goes back to the late pass (resolved while the
	/// sprites are placed; no sprite of a finished frame has this pass).
	FurnitureInSquareOrder,
}

impl DrawPass {
	/// Whether the pass writes no depth.
	pub fn is_late(self) -> bool {
		self == DrawPass::Late
	}

	/// The pass a sprite paints in when it meets no other late sprite: furniture of the square order is ordinary.
	pub fn settled(self) -> DrawPass {
		match self {
			DrawPass::FurnitureInSquareOrder => DrawPass::Ordinary,
			pass => pass,
		}
	}
}

/// Windows, doors and curtains are painted in the late pass whatever their tile's geometry says (objects.md T2).
fn is_see_through_kind(kind: Option<ObjectKind>) -> bool {
	matches!(kind, Some(ObjectKind::Window | ObjectKind::Door | ObjectKind::Curtain))
}

/// Which pass paints an object of this kind whose tile has (or has not) the geometry property `Translucent`.
///
/// `furniture_is_ordinary` is the look-only rule `translucent_objects_are_ordinary`: furniture and other translucent tiles are painted
/// in square order like any object, so the faint blades of the squares in front of them cannot cut holes in them; where such a tile
/// meets another late sprite it still goes late (`DrawPass::FurnitureInSquareOrder`). Windows, doors and curtains stay in the late pass
/// either way.
pub fn pass_of(
	kind: Option<ObjectKind>,
	geometry_translucent: bool,
	furniture_is_ordinary: bool,
) -> DrawPass {
	if is_see_through_kind(kind) {
		return DrawPass::Late;
	}
	match (geometry_translucent, furniture_is_ordinary) {
		(false, _) => DrawPass::Ordinary,
		(true, false) => DrawPass::Late,
		// pzr:fix Q115 translucent furniture joins the ordinary pass in square order unless it meets another late sprite
		(true, true) => DrawPass::FurnitureInSquareOrder,
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	const STOCK_ORDER: bool = false;
	const FURNITURE_IN_SQUARE_ORDER: bool = true;

	#[test]
	fn furniture_windows_doors_and_curtains_are_late_and_walls_are_not() {
		let pass = |kind, translucent| pass_of(kind, translucent, STOCK_ORDER);
		assert_eq!(pass(Some(ObjectKind::Plain), true), DrawPass::Late);
		assert_eq!(pass(Some(ObjectKind::Window), false), DrawPass::Late);
		assert_eq!(pass(Some(ObjectKind::Door), false), DrawPass::Late);
		assert_eq!(pass(Some(ObjectKind::Curtain), false), DrawPass::Late);
		assert_eq!(pass(Some(ObjectKind::Plain), false), DrawPass::Ordinary);
		assert_eq!(pass(None, false), DrawPass::Ordinary);
	}

	#[test]
	fn furniture_in_square_order_leaves_only_windows_doors_and_curtains_late() {
		let pass = |kind, translucent| pass_of(kind, translucent, FURNITURE_IN_SQUARE_ORDER);
		let furniture = DrawPass::FurnitureInSquareOrder;
		assert_eq!(pass(Some(ObjectKind::Plain), true), furniture);
		assert_eq!(pass(None, true), furniture);
		assert_eq!(pass(Some(ObjectKind::Window), true), DrawPass::Late);
		assert_eq!(pass(Some(ObjectKind::Door), true), DrawPass::Late);
		assert_eq!(pass(Some(ObjectKind::Curtain), false), DrawPass::Late);
		assert_eq!(pass(Some(ObjectKind::Plain), false), DrawPass::Ordinary);
	}
}
