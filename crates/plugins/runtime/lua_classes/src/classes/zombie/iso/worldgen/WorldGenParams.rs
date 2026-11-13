//! The Lua class `zombie.iso.worldgen.WorldGenParams`: what the new-game screens set for the world generator, the seed text and the cell limits of the
//! generated world (spec/sim/live-start.md LS1 e, LS31). The Lua reaches the one object as `WorldGenParams.INSTANCE`.

use std::rc::Rc;

use pz_lua::{ClassDef, Return};

use crate::support::client::state_class::StateClass;
use crate::support::client::world_generation::WorldGeneration;
use crate::support::client::{ClientState, SharedClient};
use crate::support::host::Host;
use crate::support::params::{INT, TEXT};

pub const LONG_NAME: &str = "zombie.iso.worldgen.WorldGenParams";

pub fn build(host: &Rc<Host>) -> ClassDef {
	build_over(host.client())
}

/// The class over the client state of one VM.
pub fn build_over(client: &SharedClient) -> ClassDef {
	let class = StateClass::<ClientState>::new(client, "WorldGenParams", LONG_NAME)
		.method("getSeedString", &[], "String", |c| {
			Ok(Return::Text(c.state.world_generation.borrow().seed.clone()))
		})
		.method("setSeedString", &[TEXT], "void", |c| {
			c.state.world_generation.borrow_mut().seed = c.text(0).unwrap_or_default().to_owned();
			Ok(Return::Void)
		});
	with_cell_members(class).build()
}

/// The accessor pair of one cell limit.
fn cell_pair(
	class: StateClass<ClientState>,
	name: &str,
	field: fn(&mut WorldGeneration) -> &mut i32,
) -> StateClass<ClientState> {
	class
		.method(&format!("get{name}"), &[], "int", move |c| {
			Ok(Return::Int(i64::from(*field(&mut c.state.world_generation.borrow_mut()))))
		})
		.method(&format!("set{name}"), &[INT], "void", move |c| {
			*field(&mut c.state.world_generation.borrow_mut()) = c.int(0) as i32;
			Ok(Return::Void)
		})
}

fn with_cell_members(class: StateClass<ClientState>) -> StateClass<ClientState> {
	let class = cell_pair(class, "MinXCell", |g| &mut g.min_x);
	let class = cell_pair(class, "MinYCell", |g| &mut g.min_y);
	let class = cell_pair(class, "MaxXCell", |g| &mut g.max_x);
	cell_pair(class, "MaxYCell", |g| &mut g.max_y)
}
