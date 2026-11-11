use pz_assets::PictureId;

/// One coloured, optionally textured four-cornered shape of the interface frame, in the order the draw calls were made (spec/ui/drawing.md
/// "Behaviour"). Corners and texture coordinates go top-left, top-right, bottom-right, bottom-left.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Quad {
	/// The corners in window pixels.
	pub corners: [[f32; 2]; 4],
	/// The texture coordinates in pixels of the picture; unused without a picture.
	pub uvs: [[f32; 2]; 4],
	/// The vertex colour as bytes: red, green, blue, alpha (D8).
	pub colour: [u8; 4],
	/// The image the quad samples from; none for a flat colour.
	pub picture: Option<PictureId>,
}
