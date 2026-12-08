//! The marker of a character in god mode.

/// A character with this marker is not hurt: a bite that lands on it makes no wound and no drag-down starts (spec `sim/zombie-crowd.md` CR6: the
/// stock's god mode stops the drag-down and the wounds, and leaves the bite reaction). The stock has it only in a game started with `-debug`; the
/// Lua call that sets it is ignored in any other game.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct GodMode;
