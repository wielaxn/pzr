//! The stages of one client frame, in the order a frame runs them.
//!
//! A frame is what the window shows once: the events are read, the input is turned into actions, the window is brought up to date and
//! the things that listen to the player move. The simulation ticks of [`crate::SimStage`] are a different, slower loop.

use pz_entities::Stage;

/// One stage of a client frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FrameStage {
	/// The window library's events are read and handed to the world as raw input, window events and typed text.
	Pump,
	/// Raw input becomes actions, gestures and the mouse's state.
	Input,
	/// Windows are opened and brought up to date, and the code that reacts to the player runs.
	Update,
	/// Windows whose entity is gone are closed.
	Last,
}

/// How many stages a frame has.
pub const FRAME_STAGE_COUNT: usize = 4;

impl FrameStage {
	/// Every stage, in the order a frame runs them.
	pub const ALL: [FrameStage; FRAME_STAGE_COUNT] =
		[FrameStage::Pump, FrameStage::Input, FrameStage::Update, FrameStage::Last];

	/// Position of this stage in [`FrameStage::ALL`].
	pub const fn index(self) -> usize {
		self as usize
	}
}

impl Stage for FrameStage {
	fn index(self) -> usize {
		FrameStage::index(self)
	}
}
