//! The picture a model preview element (`UI3DModel`) is drawn as: the quad that covers the element's rectangle samples a picture of a number that
//! names the element, and the painter asks the engine's 3D pass for that picture instead of the install (spec/ui/drawing.md D38).

use pz_assets::PictureId;
#[cfg(test)]
use pz_assets::LIVE_PICTURE_BASE;

use super::element_id::ElementId;

/// The bit that marks a picture number as a model preview; the install's pictures count up from 0 and never reach it, and the live pictures
/// (a playing video) start at a number above every model preview's, so no number is both.
const MODEL_PICTURE_FLAG: u32 = 0x4000_0000;

/// The picture number of the model preview element `element`.
pub fn model_picture(element: ElementId) -> PictureId {
	PictureId(MODEL_PICTURE_FLAG | element.0)
}

/// The element a picture number names, when it is a model preview.
pub fn model_element(picture: PictureId) -> Option<ElementId> {
	(picture.0 & MODEL_PICTURE_FLAG != 0).then_some(ElementId(picture.0 & !MODEL_PICTURE_FLAG))
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn a_live_picture_is_never_taken_for_a_model_preview() {
		assert_eq!(model_element(PictureId(LIVE_PICTURE_BASE)), None);
		assert_eq!(model_element(PictureId(LIVE_PICTURE_BASE + 40)), None);
		assert!(model_picture(ElementId(u32::MAX >> 2)).0 < LIVE_PICTURE_BASE);
	}

	#[test]
	fn a_model_picture_names_its_element_and_an_install_picture_names_none() {
		let picture = model_picture(ElementId(648));
		assert_eq!(model_element(picture), Some(ElementId(648)));
		assert_eq!(model_element(PictureId(12)), None);
	}
}
