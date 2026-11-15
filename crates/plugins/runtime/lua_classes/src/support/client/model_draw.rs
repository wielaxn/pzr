//! The drawing of a model preview element (`UI3DModel`): one quad over the element's rectangle that samples the picture the 3D pass makes of the
//! element's character (spec/ui/drawing.md D38). The pass is the painter's side: it asks for the picture by the element's number.

use pz_ui::{ElementId, Quad, model_picture};

use super::ClientState;

/// The class name of the model preview element.
pub const MODEL_PREVIEW_CLASS: &str = "UI3DModel";
/// The vertex colour of the quad: white, so the picture is drawn as it is.
const OPAQUE_WHITE: [u8; 4] = [255; 4];

// pzr:dev D633 the preview's picture is one quad drawn when the element renders, inside the interface clip and before the element's children; the stock draws the model after the children, through no clip
/// Draws the preview element: nothing for an element with no area.
pub fn draw(
	state: &ClientState,
	id: ElementId,
) {
	let (left, top, width, height) = {
		let tree = state.tree.borrow();
		let Some(element) = tree.get(id) else {
			return;
		};
		(
			tree.absolute_x(id) as f32,
			tree.absolute_y(id) as f32,
			element.width.floor(),
			element.height.floor(),
		)
	};
	if width < 1.0 || height < 1.0 {
		return;
	}
	state.frame.borrow_mut().push_quad(Quad {
		corners: [
			[left, top],
			[left + width, top],
			[left + width, top + height],
			[left, top + height],
		],
		uvs: [[0.0, 0.0], [width, 0.0], [width, height], [0.0, height]],
		colour: OPAQUE_WHITE,
		picture: Some(model_picture(id)),
	});
}
