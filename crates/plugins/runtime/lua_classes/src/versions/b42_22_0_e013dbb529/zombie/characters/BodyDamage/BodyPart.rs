//! The Lua class `zombie.characters.BodyDamage.BodyPart`: one of the 17 parts of a character's body, with its wounds, its treatment and the numbers
//! the health panel and the first-aid actions read and set.
//!
//! The behaviour is the world's (`pz-actors`): these methods turn Lua arguments into calls on the part's injuries and back. The names are the Lua
//! API's; what each rule does is in the sim specs (`spec/sim/injury-medicine.md`, `spec/sim/player-danger.md`).

use std::rc::Rc;

use pz_lua::ClassDef;

use super::thermal_node;
use crate::support::body_part_access::body_part_of;
use crate::support::body_part_read_members::body_part_read_members;
use crate::support::body_part_set_members::body_part_set_members;
use crate::support::body_part_wound_members::body_part_wound_members;
use crate::support::builder::ClassBuilder;
use crate::support::enums::{EnumClass, EnumValue};
use crate::support::host::Host;
use crate::support::target::Target;

pub const LONG_NAME: &str = "zombie.characters.BodyDamage.BodyPart";

pub fn build(host: &Rc<Host>) -> ClassDef {
	let b = ClassBuilder::new(host, "BodyPart", LONG_NAME);
	let b = body_part_wound_members(body_part_set_members(body_part_read_members(b)));
	b.method("getType", &[], "BodyPartType", |c| {
		let (_, part) = body_part_of(c)?;
		let ordinal = pz_actors::body_parts::BodyPart::ALL.iter().position(|&known| known == part);
		let member = EnumValue {
			class: EnumClass::BodyPartType,
			ordinal: ordinal.unwrap_or_default() as u16,
		};
		let world = c.host.world()?;
		Ok(c.host.object(&world, Target::Enum(member)))
	})
	.method("getDistToCore", &[], "float", |c| {
		Ok(pz_lua::Return::Float(thermal_node::distance_to_core(body_part_of(c)?.1)))
	})
	.method("getSkinSurface", &[], "float", |c| {
		Ok(pz_lua::Return::Float(thermal_node::skin_surface(body_part_of(c)?.1)))
	})
	.build()
}
