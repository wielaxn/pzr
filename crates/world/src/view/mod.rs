//! Reading the world: positions and ids, borrowed views of what the world holds, and the traits the rest of the engine uses.

mod area;
mod refs;
mod state;
mod traits;

pub use area::{
	BuildingId, CellPos, CellRect, ChunkPos, Level, LocalPos, RoomId, SpriteId, SquareArea,
	SquarePos, WorldRevision,
};
pub use refs::{ChunkIter, ChunkRef, ObjectIter, ObjectRef, SquareRef, SquaresOnLevel};
pub use state::{CellInfo, ErosionStatus, LoadReport, ObjectState, ReleaseReport, WorldSetup};
pub use traits::{WorldLoad, WorldView};
