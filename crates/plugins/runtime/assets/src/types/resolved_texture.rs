use super::texture_region::TextureRegion;
use crate::logic::interface_textures::TextureSize;

/// What a texture name stands for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResolvedTexture {
	/// The same for every spelling of the same texture (spec/ui/textures.md X7).
	pub key: String,
	pub size: TextureSize,
	/// Where the picture of the texture lies in its image.
	pub region: TextureRegion,
}
