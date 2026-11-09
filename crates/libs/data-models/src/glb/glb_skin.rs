/// A glTF skin: the joint nodes and their inverse bind matrices.
#[derive(Debug, Clone, PartialEq)]
pub struct GlbSkin {
	/// The skin's name.
	pub name: String,
	/// The names of the joint nodes, in joint order.
	pub joints: Vec<String>,
	/// The inverse bind matrix of each joint, sixteen numbers column by column (column-vector convention). Empty when the file has none.
	pub inverse_bind_matrices: Vec<[f32; 16]>,
}
