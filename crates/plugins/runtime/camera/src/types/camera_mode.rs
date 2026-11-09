//! Which camera made the frame.

/// Which camera made the frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CameraMode {
	/// The stock camera, following a played character.
	Stock,
	/// The free viewer camera of this client, used when nobody is played. It is our tool, not the original's.
	#[default]
	FreeViewer,
}
