//! What a character's worn clothes defend at a part of the body: `getBodyPartClothingDefense(part, bite, bullet)` (spec: sim/clothing.md D1 to D4).

use pz_items::clothing_cover::DefenseKind;
use pz_lua::Return;

use crate::support::builder::ClassBuilder;
use crate::support::character_calls::{inventory, player};
use crate::support::params::{BOOLEAN, INT};

/// Adds the clothing defense read to `IsoGameCharacter`.
pub fn clothing_defense_members(b: ClassBuilder) -> ClassBuilder {
	b.method("getBodyPartClothingDefense", &[INT, BOOLEAN, BOOLEAN], "float", |c| {
		let kind = kind_asked(c.bool(1), c.bool(2));
		let part = usize::try_from(c.int(0)).unwrap_or(usize::MAX);
		let worn = inventory(c, player(c)?)?;
		let defense = c.host.world()?.items().worn_defense(worn, kind, part);
		Ok(Return::Float(defense))
	})
}

/// A bullet defense is asked for with the bullet flag; otherwise the bite flag chooses between bites and scratches (D1).
fn kind_asked(
	bite: bool,
	bullet: bool,
) -> DefenseKind {
	if bullet {
		DefenseKind::Bullet
	} else if bite {
		DefenseKind::Bite
	} else {
		DefenseKind::Scratch
	}
}
