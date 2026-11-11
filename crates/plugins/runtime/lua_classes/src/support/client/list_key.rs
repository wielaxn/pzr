use pz_ui::ElementId;

/// Which list of elements: the root list, or the children of one element.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ListKey {
	Roots,
	Children(ElementId),
}
