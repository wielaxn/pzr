//! The screens of the client's state machine (spec/ui/boot-and-flow.md B3, B12, B13, B17).

/// The screen the machine is on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen {
	/// The main menu.
	MainMenu,
	/// The queue screen between the menu and the loading screen; a solo game leaves it at its next update (B12).
	LoadingQueue,
	/// The loading screen, while the world is built and until the click that ends it (B13 to B16).
	GameLoading,
	/// The game: the frame order of B21 and B22.
	InGame,
}
