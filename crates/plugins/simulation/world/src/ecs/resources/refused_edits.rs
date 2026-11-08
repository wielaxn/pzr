use crate::logic::edit::RefusedEdit;

/// Edits that the boundary step could not apply, oldest first, until someone takes them.
#[derive(Debug, Default)]
pub struct RefusedEdits(pub Vec<RefusedEdit>);

impl RefusedEdits {
	/// Hands over the refused edits and empties the list.
	pub fn take(&mut self) -> Vec<RefusedEdit> {
		std::mem::take(&mut self.0)
	}
}
