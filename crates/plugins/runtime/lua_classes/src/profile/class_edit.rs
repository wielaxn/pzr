//! A profile's changes laid over the hand-written classes and global functions of the base.
//!
//! The base set is never touched: the changes are applied to the copy that [`crate::registry`] builds for the host.

use std::rc::Rc;

use pz_lua::{ClassDef, MethodDef};

use super::change::Change;
use super::version_profile::Profile;
use crate::support::host::Host;

/// The classes and global functions of one API view.
pub struct ApiSet {
	pub classes: Vec<ClassDef>,
	pub functions: Vec<MethodDef>,
}

/// The set with every change of `profile` applied.
pub fn edit_set(
	set: &mut ApiSet,
	profile: &Profile,
	host: &Rc<Host>,
) {
	for change in profile.ordered_changes() {
		match change {
			Change::RenameMethod {
				class,
				base,
				profile,
			} => rename_method(set, class, base, profile),
			Change::HideMethod {
				class,
				name,
			} => hide_method(set, class, name),
			Change::HideGlobal {
				name,
			} => set.functions.retain(|f| f.name != *name),
			Change::RenameGlobal {
				base,
				profile,
			} => rename_global(set, base, profile),
			Change::HideClass {
				class,
			} => hide_class(set, class),
			Change::MoveClass {
				class,
				profile_package,
			} => move_class(set, class, profile_package),
			Change::ReplaceMethod {
				class,
				name,
				with,
			} => replace_method(set, class, name, with(host)),
			Change::ShimClass {
				class,
				with,
			} => shim_class(set, class, with(host)),
		}
	}
}

fn class_mut<'a>(
	set: &'a mut ApiSet,
	long_name: &str,
) -> Option<&'a mut ClassDef> {
	set.classes.iter_mut().find(|c| c.long_name == long_name)
}

fn rename_method(
	set: &mut ApiSet,
	class: &str,
	base: &str,
	profile: &str,
) {
	let Some(class) = class_mut(set, class) else {
		return;
	};
	for method in class.methods.iter_mut().chain(class.statics.iter_mut()) {
		if method.name == base {
			method.name = profile.to_string();
		}
	}
}

fn hide_method(
	set: &mut ApiSet,
	class: &str,
	name: &str,
) {
	let Some(class) = class_mut(set, class) else {
		return;
	};
	class.methods.retain(|m| m.name != name);
	class.statics.retain(|m| m.name != name);
}

fn rename_global(
	set: &mut ApiSet,
	base: &str,
	profile: &str,
) {
	for function in set.functions.iter_mut().filter(|f| f.name == base) {
		function.name = profile.to_string();
	}
}

/// Takes the class out; a hand-written subclass gets the parent of the hidden class.
fn hide_class(
	set: &mut ApiSet,
	class: &str,
) {
	let Some(position) = set.classes.iter().position(|c| c.long_name == class) else {
		return;
	};
	let hidden = set.classes.remove(position);
	for child in
		set.classes.iter_mut().filter(|c| c.parent.as_deref() == Some(hidden.name.as_str()))
	{
		child.parent = hidden.parent.clone();
	}
}

fn move_class(
	set: &mut ApiSet,
	class: &str,
	profile_package: &str,
) {
	let Some(class) = class_mut(set, class) else {
		return;
	};
	let simple = class.long_name.rsplit('.').next().unwrap_or_default();
	class.long_name = format!("{profile_package}.{simple}");
}

fn replace_method(
	set: &mut ApiSet,
	class: &str,
	name: &str,
	method: MethodDef,
) {
	let Some(class) = class_mut(set, class) else {
		return;
	};
	let slot = class.methods.iter_mut().chain(class.statics.iter_mut()).find(|m| m.name == name);
	match slot {
		Some(slot) => *slot = method,
		None => class.methods.push(method),
	}
}

fn shim_class(
	set: &mut ApiSet,
	class: &str,
	shim: ClassDef,
) {
	match set.classes.iter().position(|c| c.long_name == class) {
		Some(position) => set.classes[position] = shim,
		None => set.classes.push(shim),
	}
}
