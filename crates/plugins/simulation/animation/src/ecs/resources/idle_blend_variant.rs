//! Which order the tied outline points of a blend field take: drawn, or pinned to one of the two variants measured in the stock.

/// The variant of the idle blend (animation-state AS39): the points of its field lie on one line, so the order of two tied outline points
/// decides whether the breathing clip has a share (variant X: 0.989, 0.011, 0) or not (variant Y: 0, 0, 1). The stock draws it once per node
/// file at each game start; `Random` does the same here, `X` and `Y` pin it (the setting `extra-idle-blend-variant`, so a harness can play
/// the variant of the stock capture it compares with). The same order rules every node file whose field has tied outline points, the
/// sneaking idle node among them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum IdleBlendVariant {
	#[default]
	Random,
	X,
	Y,
}
