/// A material of a DirectX text file: a name and the texture file it names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Material {
	/// The material's name; meshes refer to materials by it.
	pub name: String,
	/// The texture file name, when the material gives one (`MaleBody02a.png`).
	pub texture: Option<String>,
}
