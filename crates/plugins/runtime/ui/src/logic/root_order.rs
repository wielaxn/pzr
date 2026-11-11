//! The reorder of the root list that every interface update does (spec/ui/element-tree.md T17).

use crate::logic::tree::UiTree;
use crate::types::element_id::ElementId;

/// The class name of the object tooltip, which always goes last in the root list.
pub const OBJECT_TOOLTIP_CLASS: &str = "ObjectTooltip";

/// A root element that has a parent: the stock removes it from the list and raises an engine error, which ends the frame's interface
/// update at that point (T14).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ParentedRoot(pub ElementId);

/// Puts the root list in the order of T17: elements that follow the world, then back-most elements (reversed among themselves, so their order
/// flips on every update), then the others in their earlier order, then the raised ones, then the always-on-top ones. The asks to come to
/// the top are used up.
pub fn reorder_roots(tree: &mut UiTree) -> Result<(), ParentedRoot> {
	let mut roots = tree.roots().to_vec();
	let following = match take_out_parented_and_find_followers(tree, &mut roots) {
		Ok(following) => following,
		Err(parented) => {
			tree.set_roots(roots);
			return Err(parented);
		}
	};
	move_tooltip_to_end(tree, &mut roots);
	let raised = tree.take_raise_requests();
	raise_to_end(tree, &mut roots, &raised);
	move_back_most_to_start(tree, &mut roots);
	for id in following {
		move_to_start(&mut roots, id);
	}
	tree.set_roots(roots);
	Ok(())
}

/// Pass 1 (from the end): a root with a parent is removed and reported; the elements that follow the world are remembered front to back.
fn take_out_parented_and_find_followers(
	tree: &UiTree,
	roots: &mut Vec<ElementId>,
) -> Result<Vec<ElementId>, ParentedRoot> {
	let mut following = Vec::new();
	for position in (0..roots.len()).rev() {
		let id = roots[position];
		let Some(element) = tree.get(id) else {
			continue;
		};
		if element.parent.is_some() {
			roots.remove(position);
			return Err(ParentedRoot(id));
		}
		if element.follow_game_world {
			following.push(id);
		}
	}
	Ok(following)
}

fn move_tooltip_to_end(
	tree: &UiTree,
	roots: &mut Vec<ElementId>,
) {
	let is_tooltip = |id: &ElementId| {
		tree.get(*id).is_some_and(|element| element.class_name == OBJECT_TOOLTIP_CLASS)
	};
	if let Some(position) = roots.iter().position(is_tooltip) {
		let tooltip = roots.remove(position);
		roots.push(tooltip);
	}
}

/// Pass 2 (from the start): the always-on-top elements and those asked to come to the top are taken out and appended in the order found.
fn raise_to_end(
	tree: &UiTree,
	roots: &mut Vec<ElementId>,
	raised: &[ElementId],
) {
	let wanted = |id: &ElementId| {
		raised.contains(id) || tree.get(*id).is_some_and(|element| element.always_on_top)
	};
	let (kept, moved): (Vec<ElementId>, Vec<ElementId>) = roots.iter().partition(|id| !wanted(id));
	*roots = kept;
	roots.extend(moved);
}

/// Pass 3 (from the start): each back-most element is moved to the front, one after the other.
fn move_back_most_to_start(
	tree: &UiTree,
	roots: &mut [ElementId],
) {
	for position in 0..roots.len() {
		let id = roots[position];
		if tree.get(id).is_some_and(|element| element.back_most) {
			roots[..=position].rotate_right(1);
		}
	}
}

fn move_to_start(
	roots: &mut Vec<ElementId>,
	id: ElementId,
) {
	if let Some(position) = roots.iter().position(|&root| root == id) {
		roots.remove(position);
		roots.insert(0, id);
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	fn tree_with(count: usize) -> (UiTree, Vec<ElementId>) {
		let mut tree = UiTree::new();
		let ids: Vec<ElementId> = (0..count).map(|_| tree.create("UIElement", None)).collect();
		tree.set_roots(ids.clone());
		(tree, ids)
	}

	#[test]
	fn a_raised_element_goes_to_the_end_and_the_asks_are_used_up() {
		let (mut tree, ids) = tree_with(4);
		tree.request_bring_to_top(ids[1]);
		reorder_roots(&mut tree).unwrap();
		assert_eq!(tree.roots(), [ids[0], ids[2], ids[3], ids[1]]);
		reorder_roots(&mut tree).unwrap();
		assert_eq!(tree.roots(), [ids[0], ids[2], ids[3], ids[1]]);
	}

	#[test]
	fn always_on_top_stays_in_front_of_a_raised_element() {
		let (mut tree, ids) = tree_with(4);
		tree.get_mut(ids[3]).unwrap().always_on_top = true;
		tree.request_bring_to_top(ids[0]);
		reorder_roots(&mut tree).unwrap();
		assert_eq!(tree.roots(), [ids[1], ids[2], ids[0], ids[3]]);
	}

	#[test]
	fn two_back_most_elements_swap_places_at_every_update() {
		let (mut tree, ids) = tree_with(4);
		tree.get_mut(ids[2]).unwrap().back_most = true;
		tree.get_mut(ids[3]).unwrap().back_most = true;
		reorder_roots(&mut tree).unwrap();
		assert_eq!(tree.roots(), [ids[3], ids[2], ids[0], ids[1]]);
		reorder_roots(&mut tree).unwrap();
		assert_eq!(tree.roots(), [ids[2], ids[3], ids[0], ids[1]]);
	}

	#[test]
	fn three_back_most_elements_alternate_between_two_orders() {
		let (mut tree, ids) = tree_with(3);
		for id in &ids {
			tree.get_mut(*id).unwrap().back_most = true;
		}
		reorder_roots(&mut tree).unwrap();
		assert_eq!(tree.roots(), [ids[2], ids[1], ids[0]]);
		reorder_roots(&mut tree).unwrap();
		assert_eq!(tree.roots(), [ids[0], ids[1], ids[2]]);
	}

	#[test]
	fn elements_that_follow_the_world_go_behind_the_back_most_ones() {
		let (mut tree, ids) = tree_with(3);
		tree.get_mut(ids[1]).unwrap().follow_game_world = true;
		tree.get_mut(ids[2]).unwrap().back_most = true;
		reorder_roots(&mut tree).unwrap();
		assert_eq!(tree.roots(), [ids[1], ids[2], ids[0]]);
	}

	#[test]
	fn a_root_with_a_parent_is_taken_out_and_reported() {
		let (mut tree, ids) = tree_with(2);
		tree.add_child(ids[0], ids[1]);
		assert_eq!(reorder_roots(&mut tree), Err(ParentedRoot(ids[1])));
	}
}
