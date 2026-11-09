//! The tree fade's numbers that outlast a picture (spec tree-fade.md TF2): the fade and crown values of every tree object drawn so far, and
//! the clock of the frame being drawn.

use crate::world::trees::fade::{TreeClock, TreeFadeStates};

/// The numbers of the trees and the host's clock for the frame being drawn.
#[derive(Default)]
pub struct TreeFades {
	pub states: TreeFadeStates,
	/// `None`: the settled picture (the harness, a view the host gives no clock). With a clock the trees step once per drawn frame (TF8).
	pub clock: Option<TreeClock>,
	/// The character is in a vehicle (the step doubles, TF8). The renderer is given no vehicle yet: always false.
	pub in_vehicle: bool,
	/// The player aims: every tree on the screen is flagged (TF3 a). Set with the played body.
	pub aiming: bool,
}
