/// One element of the vertex layout a text model declares, in the order the vertex lines carry them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VertexElement {
	/// Three floats: the position.
	Position,
	/// Three floats: the normal.
	Normal,
	/// Three floats: the tangent.
	Tangent,
	/// Two floats: the texture coordinate.
	TextureCoord,
	/// Four floats: the bone weights (-1 marks an unused slot in the stock skinned file).
	BlendWeight,
	/// Four integers: the bone indices.
	BlendIndex,
}

impl VertexElement {
	/// The element a layout line names.
	pub fn from_name(name: &str) -> Option<Self> {
		Some(match name {
			"VertexArray" => Self::Position,
			"NormalArray" => Self::Normal,
			"TangentArray" => Self::Tangent,
			"TextureCoordArray" => Self::TextureCoord,
			"BlendWeightArray" => Self::BlendWeight,
			"BlendIndexArray" => Self::BlendIndex,
			_ => return None,
		})
	}
}
