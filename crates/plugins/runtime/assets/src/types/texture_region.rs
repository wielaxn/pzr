use super::picture_id::PictureId;

/// The rectangle of an image a texture stands for, in pixels of that image (the trimmed picture of a sub-texture, or a whole file).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TextureRegion {
	pub picture: PictureId,
	pub x: i32,
	pub y: i32,
	pub width: i32,
	pub height: i32,
}
