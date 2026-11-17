//! The Lua class `zombie.MapGroups`: the groups of map folders the map choice screens build (spec/ui/core-and-misc-api.md N11). `createGroups()` lists the map
//! folders of the install and joins the maps that build on each other; the world's map setting is a group's folders joined with `;`.
//!
//! Mods are not read yet: the groups are those of the installed game.

use std::rc::Rc;

use pz_lua::{ClassDef, Exception, ParamType, Return, Value};

use crate::support::client::map_folders::{MAP_SEPARATOR, challenge_map_groups, map_groups};
use crate::support::client::state_class::{Cx, StateClass, nothing};
use crate::support::client::{ClientState, SharedClient};
use crate::support::host::Host;
use crate::support::params::{BOOLEAN, INT, class};

pub const LONG_NAME: &str = "zombie.MapGroups";
const CLASS_NAME: &str = "MapGroups";
const ACTIVE_MODS: &str = "ActiveMods";

pub fn build(host: &Rc<Host>) -> ClassDef {
	build_over(host.client())
}

fn create_groups(c: &Cx<'_, '_, ClientState>) -> Result<Return, Exception> {
	let install = c.state.install.borrow().clone();
	let groups = install.map(|install| map_groups(&install)).unwrap_or_default();
	c.state.map_groups.with(c.call(), |slot| *slot = groups)?;
	nothing()
}

/// `createGroups(mods, a, include)`: with the last flag on, the groups of the challenges' maps follow the maps' (measured on the stock client: 2 groups, the second `challengemaps/Tutorial`).
fn create_groups_with_challenges(c: &Cx<'_, '_, ClientState>) -> Result<Return, Exception> {
	let install = c.state.install.borrow().clone();
	let mut groups = install.as_ref().map(|install| map_groups(install)).unwrap_or_default();
	if c.bool(2) {
		groups.extend(install.as_ref().map(|install| challenge_map_groups(install)).unwrap_or_default());
	}
	c.state.map_groups.with(c.call(), |slot| *slot = groups)?;
	nothing()
}

fn group_folders(
	c: &Cx<'_, '_, ClientState>,
	index: i64,
) -> Result<Vec<String>, Exception> {
	let group = c.state.map_groups.with(c.call(), |groups| {
		usize::try_from(index).ok().and_then(|at| groups.get(at).cloned())
	})?;
	group.ok_or_else(|| Exception(format!("the map group {index} does not exist")))
}

/// The class over the client state of one VM.
pub fn build_over(client: &SharedClient) -> ClassDef {
	let with_mods: [&[ParamType]; 3] =
		[&[], &[class(ACTIVE_MODS), BOOLEAN], &[class(ACTIVE_MODS), BOOLEAN, BOOLEAN]];
	let mut class_def = StateClass::<ClientState>::new(client, CLASS_NAME, LONG_NAME)
		.constructor(&[], |c| Ok(c.state.map_groups.make(CLASS_NAME, Vec::new())));
	for params in with_mods {
		class_def = if params.len() == 3 {
			class_def.method("createGroups", params, "void", create_groups_with_challenges)
		} else {
			class_def.method("createGroups", params, "void", create_groups)
		};
	}
	class_def
		.method("getNumberOfGroups", &[], "int", |c| {
			Ok(Return::Int(c.state.map_groups.with(c.call(), |groups| groups.len())? as i64))
		})
		// every folder of every group, in the groups' order
		.method("getAllMapsInOrder", &[], "ArrayList", |c| {
			let folders: Vec<Value> = c
				.state
				.map_groups
				.with(c.call(), |groups| groups.iter().flatten().cloned().collect::<Vec<String>>())?
				.iter()
				.map(|folder| Value::text(folder))
				.collect();
			Ok(c.state.lists.make("ArrayList", folders))
		})
		.method("getMapDirectoriesInGroup", &[INT], "ArrayList", |c| {
			let folders = group_folders(c, c.int(0))?;
			Ok(c.state.lists.make("ArrayList", folders.iter().map(|f| Value::text(f)).collect()))
		})
		.method("setWorld", &[INT], "void", |c| {
			let folders = group_folders(c, c.int(0))?;
			c.state.setup.borrow_mut().map = Some(folders.join(&MAP_SEPARATOR.to_string()));
			nothing()
		})
		.build()
}
