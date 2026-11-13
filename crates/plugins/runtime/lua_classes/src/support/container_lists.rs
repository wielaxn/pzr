//! The list `getItems` returns: one list object for each container, kept for the life of the host and always showing what the container holds
//! (spec: sim/inventory-engine.md CO3: the list is the container's own, live).

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::{Rc, Weak};

use pz_items::inventory::ContainerId;
use pz_lua::{HOST_OBJECT_KIND, HandleBits, Lua, Return, Value};

use crate::support::client::object_store::LiveSource;
use crate::support::host::Host;
use crate::support::target::Target;

/// The class name of the lists the host makes.
const LIST_CLASS: &str = "ArrayList";

/// The list objects made so far, by container.
#[derive(Default)]
pub struct ContainerLists {
	raws: RefCell<HashMap<ContainerId, u64>>,
}

impl ContainerLists {
	/// The list of the container's items: the one made before, else a new one that follows the container.
	pub fn list_of(
		&self,
		host: &Host,
		container: ContainerId,
	) -> Return {
		if let Some(&raw) = self.raws.borrow().get(&container) {
			return list_object(raw);
		}
		let source = items_source(host.handle(), container);
		let made = host.client().lists.make_live(LIST_CLASS, Vec::new(), source);
		if let Return::Object {
			bits,
			..
		} = &made
		{
			self.raws.borrow_mut().insert(container, bits.raw);
		}
		made
	}
}

fn list_object(raw: u64) -> Return {
	Return::Object {
		bits: HandleBits {
			raw,
			kind: HOST_OBJECT_KIND,
		},
		class: LIST_CLASS.to_owned(),
	}
}

/// What the list holds whenever it is used: the item objects of the container, in order.
fn items_source(
	host: Weak<Host>,
	container: ContainerId,
) -> LiveSource<Vec<Value>> {
	Rc::new(move |lua| {
		host.upgrade().map(|host| item_values(&host, lua, container)).unwrap_or_default()
	})
}

fn item_values(
	host: &Host,
	lua: &Lua,
	container: ContainerId,
) -> Vec<Value> {
	let Ok(world) = host.world() else {
		return Vec::new();
	};
	let items = world.items().container(container).items().to_vec();
	items
		.into_iter()
		.filter_map(|item| match host.object(&world, Target::Item(item)) {
			Return::Object {
				bits,
				class,
			} => lua.make_object(bits, &class).ok(),
			_ => None,
		})
		.collect()
}
