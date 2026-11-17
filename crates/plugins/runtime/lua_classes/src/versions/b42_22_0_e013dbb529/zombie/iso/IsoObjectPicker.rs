//! The Lua class `zombie.iso.IsoObjectPicker`: the object under a screen point (spec: sim/world-interaction.md WI30 to WI33).
//!
//! The picks answer from the map and the picture packs, not from the last frame's draw list (D653).

use std::rc::Rc;

use pz_lua::{ClassDef, Constant, Exception, Return};
use pz_world::ObjectKind;

use crate::support::builder::{ClassBuilder, Ctx};
use crate::support::host::Host;
use crate::support::object_picker::Candidate;
use crate::support::object_picker::pointer::pick_at;
use crate::support::params::{BOOLEAN, INT};
use crate::support::target::Target;

pub const LONG_NAME: &str = "zombie.iso.IsoObjectPicker";

const CLASS_NAME: &str = "IsoObjectPicker";

pub fn build(host: &Rc<Host>) -> ClassDef {
	let b = whatever_is_there(ClassBuilder::new(host, CLASS_NAME, LONG_NAME));
	let mut class = typed_picks(b).build();
	// the one picker the shipped Lua reaches as `IsoObjectPicker.Instance`
	class.constants.push((
		"Instance".to_owned(),
		Constant::JavaValue {
			class: Some(CLASS_NAME.to_owned()),
			text: "zombie.iso.IsoObjectPicker@1".to_owned(),
		},
	));
	class
}

/// The Lua object of the candidate: the object of the map at its place.
fn object_of(
	c: &Ctx<'_, '_>,
	candidate: &Candidate,
) -> Result<Return, Exception> {
	let sprite = c.host.client().sprites.borrow_mut().number_of(&candidate.sprite);
	let (object, _) = c.host.object_book().map_object(candidate.square, candidate.index, sprite, candidate.kind);
	let world = c.host.world()?;
	Ok(c.host.object(&world, Target::Object(object)))
}

/// The best object of the kinds `wanted` under the point, or nil.
fn best_of(
	c: &Ctx<'_, '_>,
	wanted: impl Fn(&Candidate) -> bool,
) -> Result<Return, Exception> {
	let point = (c.int(0) as f32, c.int(1) as f32);
	match pick_at(c.host, point).iter().find(|candidate| wanted(candidate)) {
		Some(candidate) => object_of(c, candidate),
		None => Ok(Return::Null),
	}
}

/// `ContextPick` and `Pick`: the best object of any kind.
fn whatever_is_there(b: ClassBuilder) -> ClassBuilder {
	b.method("ContextPick", &[INT, INT], "IsoObject", |c| best_of(c, |_| true))
		.method("Pick", &[INT, INT], "IsoObject", |c| best_of(c, |_| true))
}

fn is_kind(
	candidate: &Candidate,
	kind: ObjectKind,
) -> bool {
	candidate.kind == kind
}

fn typed_picks(b: ClassBuilder) -> ClassBuilder {
	// pzr:dev D653 a door is picked when the call asks for the transparent one and never otherwise: the map has no fading walls, so no door is drawn opaque
	b.method("PickDoor", &[INT, INT, BOOLEAN], "IsoObject", |c| {
		if !c.bool(2) {
			return Ok(Return::Null);
		}
		best_of(c, |candidate| is_kind(candidate, ObjectKind::Door))
	})
	.method("PickWindow", &[INT, INT], "IsoObject", |c| best_of(c, |candidate| is_kind(candidate, ObjectKind::Window)))
	.method("PickWindowFrame", &[INT, INT], "IsoObject", |c| {
		best_of(c, |candidate| is_kind(candidate, ObjectKind::WindowFrame))
	})
	.method("PickTree", &[INT, INT], "IsoObject", |c| best_of(c, |candidate| is_kind(candidate, ObjectKind::Tree)))
	// pzr:dev D654 the map has no built objects, hoppables, corpses or vehicles to pick yet: those picks answer nil
	.method("PickThumpable", &[INT, INT], "IsoObject", |_| Ok(Return::Null))
	.method("PickHoppable", &[INT, INT], "IsoObject", |_| Ok(Return::Null))
	.method("PickCorpse", &[INT, INT], "IsoObject", |_| Ok(Return::Null))
	.method("PickVehicle", &[INT, INT], "BaseVehicle", |_| Ok(Return::Null))
}
