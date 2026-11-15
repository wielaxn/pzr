//! The global functions that tell a network about a change and that single player calls all the same: they do nothing there (spec:
//! sim/timed-actions.md "Engine surface").

use std::rc::Rc;

use pz_lua::{MethodDef, Overload, Return};

use crate::support::host::Host;

/// The notices the actions and the container calls send; each takes any arguments and answers nothing.
const NOTICES: [&str; 8] = [
	"sendEquip",
	"sendAddItemToContainer",
	"sendRemoveItemFromContainer",
	"syncItemFields",
	"syncItemActivated",
	"sendSyncPlayerFields",
	"sendPlayerEffects",
	"sendItemStats",
];

/// The id a transaction of items has in single player: there is nothing to wait for, so every one is the same.
const SINGLE_PLAYER_TRANSACTION: i64 = 0;

// pzr:dev D402 the network notices and the item transactions do nothing in single player: nobody is told and every transaction id is 0
pub fn functions(_host: &Rc<Host>) -> Vec<MethodDef> {
	let mut functions: Vec<MethodDef> = NOTICES
		.iter()
		.map(|name| MethodDef::single(name, Overload::any_arguments("void", |_| Ok(Return::Void))))
		.collect();
	functions.push(MethodDef::single(
		"sendServerCommand",
		Overload::any_arguments("void", |_| Ok(Return::Void)),
	));
	functions.push(MethodDef::single(
		"createItemTransaction",
		Overload::any_arguments("int", |_| Ok(Return::Int(SINGLE_PLAYER_TRANSACTION))),
	));
	functions.push(MethodDef::single(
		"removeItemTransaction",
		Overload::any_arguments("void", |_| Ok(Return::Void)),
	));
	functions
}
