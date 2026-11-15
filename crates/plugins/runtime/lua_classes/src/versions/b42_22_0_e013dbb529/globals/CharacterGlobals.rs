//! The global functions of the character's skills and recipes the start path calls: the experience the Strength and Fitness timers take away and the name a
//! recipe is shown by (spec/sim/player-creation.md PS4, PS5).

use std::rc::Rc;

use pz_actors::Skills;
use pz_lua::{MethodDef, Return};

use crate::support::builder::ClassBuilder;
use crate::support::host::{Host, fail};
use crate::support::params::{DOUBLE, FLOAT, INT, TEXT, class, nothing};
use crate::support::target::Target;

/// How much a ten-minute step adds to the Strength and Fitness timers (spec/ui/debug-options.tsv `Cheat.Player.FastLooseXp`: 10, and 30000 with the cheat).
const LOSING_XP_TICK: f64 = 10.0;
/// The experience a timer that ran out takes away (the same row: -1, and -100 with the cheat).
const LOSING_XP_VALUE: f64 = -1.0;

/// The global functions, as the methods of one throwaway class.
pub fn functions(host: &Rc<Host>) -> Vec<MethodDef> {
	ClassBuilder::new(host, "CharacterGlobals", "CharacterGlobals")
		.static_fn("getLoosingXpTick", &[DOUBLE], "double", |_| Ok(Return::Double(LOSING_XP_TICK)))
		.static_fn("getLoosingXpValue", &[], "double", |_| Ok(Return::Double(LOSING_XP_VALUE)))
		// pzr:dev D296 a recipe is shown by its own name: the translated recipe names are not read yet
		.static_fn("getRecipeDisplayName", &[TEXT], "String", |c| {
			Ok(Return::Text(c.text(0)?.to_owned()))
		})
		// The global `addXpMultiplier(player, perk, multiplier, minLevel, maxLevel)` gives the character's skill an entry that raises what boosted additions
		// give (spec skills-traits X7); there is nobody to tell in single player.
		.static_fn(
			"addXpMultiplier",
			&[class("IsoGameCharacter"), class("Perk"), FLOAT, INT, INT],
			"void",
			|c| {
				let Target::Player(character) = c.character_arg(0)? else {
					return Err(fail("argument 1 is not a player"));
				};
				let (perk, value, last_level) = (c.perk_arg(1)?, c.float32(2), c.int32(4));
				c.host
					.world_mut()?
					.change_part(character, |skills: &mut Skills| {
						skills.add_multiplier(perk, value, last_level);
					})
					.map_err(fail)?;
				nothing()
			},
		)
		.build()
		.statics
}
