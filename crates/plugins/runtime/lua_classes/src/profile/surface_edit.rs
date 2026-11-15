//! A profile's changes laid over the surface list, so the placeholders (the names with no hand-written class) follow the profile as the
//! hand-written classes do. Every edit finds nothing to do when the list already shows the profile's names (a profile's own list file).

use super::change::Change;
use super::version_profile::Profile;
use crate::logic::surface::{Member, MemberKind, ShapeEntry, SurfaceList};

/// Interfaces carry this word in front of their qualified name in the list.
const INTERFACE_PREFIX: &str = "interface ";

/// The list with every change of `profile` applied.
pub fn edit_surface(
	surface: &mut SurfaceList,
	profile: &Profile,
) {
	for change in profile.ordered_changes() {
		match change {
			Change::RenameMethod {
				class,
				base,
				profile,
			} => rename_method(surface, class, base, profile),
			Change::HideMethod {
				class,
				name,
			} => hide_method(surface, class, name),
			Change::HideGlobal {
				name,
			} => surface.global_functions.retain(|f| f.name != *name),
			Change::RenameGlobal {
				base,
				profile,
			} => rename_global(surface, base, profile),
			Change::HideClass {
				class,
			} => hide_class(surface, class),
			Change::MoveClass {
				class,
				profile_package,
			} => move_class(surface, class, profile_package),
			Change::ReplaceMethod {
				..
			}
			| Change::ShimClass {
				..
			} => {}
		}
	}
}

/// The class name with the interface word taken off.
fn plain(name: &str) -> &str {
	name.strip_prefix(INTERFACE_PREFIX).unwrap_or(name)
}

fn is_class(
	listed: &str,
	wanted: &str,
) -> bool {
	plain(listed) == wanted
}

fn rename_method(
	surface: &mut SurfaceList,
	class: &str,
	base: &str,
	profile: &str,
) {
	let renamed = |name: &mut String| {
		if name == base {
			*name = profile.to_string();
		}
	};
	surface.classes.iter_mut().filter(|c| is_class(&c.long_name, class)).for_each(|c| {
		c.methods.iter_mut().for_each(renamed);
	});
	surface.class_tables.iter_mut().filter(|t| is_class(&t.class, class)).for_each(|t| {
		for member in t.members.iter_mut().filter(|m| m.kind == MemberKind::Function) {
			renamed(&mut member.name);
		}
	});
	surface
		.signatures
		.iter_mut()
		.filter(|s| is_class(&s.class, class))
		.for_each(|s| renamed(&mut s.name));
}

fn hide_method(
	surface: &mut SurfaceList,
	class: &str,
	name: &str,
) {
	surface.classes.iter_mut().filter(|c| is_class(&c.long_name, class)).for_each(|c| {
		c.methods.retain(|m| m != name);
	});
	surface.class_tables.iter_mut().filter(|t| is_class(&t.class, class)).for_each(|t| {
		t.members.retain(|m| !(m.kind == MemberKind::Function && m.name == name));
	});
	surface.signatures.retain(|s| !(is_class(&s.class, class) && s.name == name));
}

fn rename_global(
	surface: &mut SurfaceList,
	base: &str,
	profile: &str,
) {
	for function in surface.global_functions.iter_mut().filter(|f| f.name == base) {
		function.name = profile.to_string();
	}
}

fn hide_class(
	surface: &mut SurfaceList,
	class: &str,
) {
	surface.classes.retain(|c| !is_class(&c.long_name, class));
	let hidden_paths: Vec<String> = surface
		.class_tables
		.iter()
		.filter(|t| is_class(&t.class, class))
		.map(|t| t.path.clone())
		.collect();
	surface.class_tables.retain(|t| !is_class(&t.class, class));
	surface.signatures.retain(|s| !is_class(&s.class, class));
	surface.constants.retain(|c| !hidden_paths.contains(&c.path));
	let (package, simple) = split_name(class);
	for shape in surface.shapes.iter_mut().filter(|s| s.path == package) {
		shape.members.retain(|m| !(m.kind == MemberKind::ClassTable && m.name == simple));
	}
}

fn move_class(
	surface: &mut SurfaceList,
	class: &str,
	profile_package: &str,
) {
	let (package, simple) = split_name(class);
	let moved = format!("{profile_package}.{simple}");
	let relabel = |name: &mut String| {
		if is_class(name, class) {
			let prefix = &name[..name.len() - plain(name).len()];
			*name = format!("{prefix}{moved}");
		}
	};
	surface.classes.iter_mut().for_each(|c| relabel(&mut c.long_name));
	surface.class_tables.iter_mut().for_each(|t| relabel(&mut t.class));
	surface.signatures.iter_mut().for_each(|s| relabel(&mut s.class));
	surface.constants.iter_mut().for_each(|c| relabel(&mut c.class));
	for shape in surface.shapes.iter_mut().filter(|s| s.path == package) {
		shape.members.retain(|m| !(m.kind == MemberKind::ClassTable && m.name == simple));
	}
	add_to_package(surface, profile_package, simple);
}

/// The class table member `simple` in the shape of `package` (the shape is made when the list has none).
fn add_to_package(
	surface: &mut SurfaceList,
	package: &str,
	simple: &str,
) {
	let member = Member {
		name: simple.to_string(),
		kind: MemberKind::ClassTable,
	};
	match surface.shapes.iter_mut().find(|s| s.path == package) {
		Some(shape) => shape.members.push(member),
		None => surface.shapes.push(ShapeEntry {
			path: package.to_string(),
			members: vec![member],
		}),
	}
}

/// The package and the simple name of a qualified class name.
fn split_name(class: &str) -> (&str, &str) {
	class.rsplit_once('.').unwrap_or(("", class))
}
