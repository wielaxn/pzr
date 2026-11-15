//! What an item tooltip helper (`ObjectTooltip`) holds that the Lua sets: whether it only measures, the weight of the stack it is for and the character
//! it is for (spec/ui/windows-and-widgets.md W4, spec/ui/widgets-java.md V2).

use pz_lua::Value;

#[derive(Clone, Debug, Default)]
pub struct TooltipState {
	/// While set, the drawing calls of the helper draw nothing and only the sizes are worked out.
	pub measure_only: bool,
	pub weight_of_stack: f32,
	pub character: Option<Value>,
}
