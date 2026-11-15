//! The picture a model preview element (`UI3DModel`) is drawn as: the quad that covers the element's rectangle samples a picture of a number that
//! names the element, and the painter asks the engine's 3D pass for that picture instead of the install (spec/ui/drawing.md D38).

use pz_assets::PictureId;

use super::element_id::ElementId;

/// The bit that marks a picture number as a model preview; the install's pictures count up from 0 and never reach it.
const MODEL_PICTURE_FLAG: u32 = 0x8000_0000;

/// The picture number of the model preview element `element`.
pub fn model_picture(element: ElementId) -> PictureId {
	PictureId(MODEL_PICTURE_FLAG | element.0)
}

/// The element a picture number names, when it is a model preview.
pub fn model_element(picture: PictureId) -> Option<ElementId> {
	(picture.0 & MODEL_PICTURE_FLAG != 0).then(|| ElementId(picture.0 & !MODEL_PICTURE_FLAG))
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn a_model_picture_names_its_element_and_an_install_picture_names_none() {
		let picture = model_picture(ElementId(648));
		assert_eq!(model_element(picture), Some(ElementId(648)));
		assert_eq!(model_element(PictureId(12)), None);
	}
}
