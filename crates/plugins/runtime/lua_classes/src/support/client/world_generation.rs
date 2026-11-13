//! The parameters of the world generator the new-game screens set (spec/sim/live-start.md LS1 e, LS31): the seed text and the cell limits of the
//! generated world, and the list of Lua files the generator's loader found.

/// What the screens set before the game starts.
#[derive(Clone, Debug, Default)]
pub struct WorldGeneration {
	pub seed: String,
	/// The generated world's cell limits (the lowest and highest cell along x and y).
	pub min_x: i32,
	pub min_y: i32,
	pub max_x: i32,
	pub max_y: i32,
	/// The files `getFiles` listed last, as paths below the install's media folder.
	pub files: Vec<String>,
}
