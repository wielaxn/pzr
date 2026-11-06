//! Why an access by handle failed.

use std::fmt;

/// What went wrong when an entity was looked up by id or handle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EntityError {
	/// The entity was despawned, or never existed in this store. A stale handle always ends here, however
	/// many entities have reused its slot since.
	Stale,
	/// The entity is alive but does not carry the component that was asked for.
	Missing,
	/// The handle names a different kind than the entity it points at.
	WrongKind,
	/// The shard number is not one of this store's shards.
	UnknownShard,
}

impl fmt::Display for EntityError {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		match self {
			EntityError::Stale => write!(f, "the entity no longer exists"),
			EntityError::Missing => write!(f, "the entity does not have that component"),
			EntityError::WrongKind => write!(f, "the handle's kind does not match the entity"),
			EntityError::UnknownShard => write!(f, "the store has no such shard"),
		}
	}
}

impl std::error::Error for EntityError {}

impl From<hecs::NoSuchEntity> for EntityError {
	fn from(_: hecs::NoSuchEntity) -> Self {
		EntityError::Stale
	}
}

impl From<hecs::ComponentError> for EntityError {
	fn from(error: hecs::ComponentError) -> Self {
		match error {
			hecs::ComponentError::NoSuchEntity => EntityError::Stale,
			hecs::ComponentError::MissingComponent(_) => EntityError::Missing,
		}
	}
}

impl From<hecs::QueryOneError> for EntityError {
	fn from(error: hecs::QueryOneError) -> Self {
		match error {
			hecs::QueryOneError::NoSuchEntity => EntityError::Stale,
			hecs::QueryOneError::Unsatisfied => EntityError::Missing,
		}
	}
}
