//! The screens of the client's state machine the Lua can name (spec/ui/boot-and-flow.md B3, B11): an object of a screen class carries its kind as
//! its raw name, so `forceChangeState(screen)` can tell them apart.

/// A screen of the machine.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScreenKind {
	/// The terms screen (`TermsOfServiceState`).
	Terms,
	/// The main menu (`MainScreenState`).
	MainMenu,
	/// The queue screen (`LoadingQueueState`): the step between the menu and the loading screen.
	LoadingQueue,
}

impl ScreenKind {
	/// The raw name of the screen's Lua object.
	pub const fn raw(self) -> u64 {
		match self {
			ScreenKind::Terms => 0,
			ScreenKind::MainMenu => 1,
			ScreenKind::LoadingQueue => 2,
		}
	}

	/// The screen a Lua object of one of the screen classes stands for.
	pub fn from_raw(raw: u64) -> Option<ScreenKind> {
		[ScreenKind::Terms, ScreenKind::MainMenu, ScreenKind::LoadingQueue]
			.into_iter()
			.find(|kind| kind.raw() == raw)
	}
}
