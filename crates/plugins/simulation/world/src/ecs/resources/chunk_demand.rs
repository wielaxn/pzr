use crate::logic::view::SquareArea;

/// The areas that must be loaded this tick. Whoever needs squares (the players' views, the population) adds the area before the World
/// stage; the chunk systems make what is missing and let go of what no area touches.
#[derive(Debug, Default)]
pub struct ChunkDemand {
	pub areas: Vec<SquareArea>,
}
