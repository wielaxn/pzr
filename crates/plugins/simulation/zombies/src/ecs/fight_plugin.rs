//! The fight plugin: what a zombie does once it reaches its target (lunge, attack, stagger, knock-down, eat), the damage it takes, the
//! wounds it makes and the thumps it puts on doors and windows.
//!
//! Without this plugin zombies chase and stop beside their target, as the zombies plugin alone makes them. With it, the systems below
//! run in the Zombies stage after the chase, and every decision only the client can make (an attack landing, a knock-down, a thump)
//! comes in as a report in [`FightReports`] and goes out as events in [`FightEvents`].

use pz_actors::{BitesTaken, WeaponHits};
use pz_entities::{Plugin, PluginCtx, PluginKey, deps};
use pz_stages::{SimStage, insert_unless_present};
use pz_world::WorldPlugin;

use crate::ecs::plugin::ZombiesPlugin;
use crate::ecs::resources::fight_reports::{FightEvents, FightReports};
use crate::ecs::systems::advance_fights::advance_fights;
use crate::ecs::systems::down_the_dead::down_the_dead;
use crate::ecs::systems::equip_fighters::equip_fighters;
use crate::ecs::systems::hurt_zombies::hurt_zombies;
use crate::ecs::systems::land_bites::land_bites;
use crate::ecs::systems::move_fighters::move_fighters;
use crate::ecs::systems::publish_melee_targets::publish_melee_targets;
use crate::ecs::systems::publish_state_names::publish_state_names;
use crate::ecs::systems::slow_attacked::slow_attacked;
use crate::ecs::systems::take_fight_reports::take_fight_reports;
use crate::ecs::systems::thump_objects::thump_objects;
use crate::ecs::systems::wound_landed_victims::wound_landed_victims;
use crate::logic::fight::tunables::FightTunables;

/// Gives an app the fight. It reads the Toughness option from the actors plugin's `SimOptions` when the app has one and takes the stock
/// option when not.
pub struct ZombieFightPlugin;

impl Plugin for ZombieFightPlugin {
	fn dependencies(&self) -> Vec<PluginKey> {
		deps![ZombiesPlugin, WorldPlugin]
	}

	fn build(
		&self,
		ctx: &mut PluginCtx<'_>,
	) {
		insert_unless_present(ctx, FightTunables::default());
		insert_unless_present(ctx, FightReports::default());
		insert_unless_present(ctx, FightEvents::default());
		insert_unless_present(ctx, WeaponHits::default());
		insert_unless_present(ctx, BitesTaken::default());
		let stage = SimStage::Zombies;
		ctx.add_exclusive(stage, equip_fighters);
		ctx.add_system(stage, take_fight_reports);
		ctx.add_system(stage, hurt_zombies);
		// the zombies move before they are asked about contact, so that a lunging zombie a pile pushed back is moved to its contact distance again before its attack starts
		ctx.add_system(stage, move_fighters);
		ctx.add_system(stage, advance_fights);
		ctx.add_system(stage, publish_melee_targets);
		ctx.add_system(stage, publish_state_names);
		ctx.add_system(stage, land_bites);
		ctx.add_system(stage, wound_landed_victims).after(land_bites);
		ctx.add_system(stage, down_the_dead).after(wound_landed_victims);
		ctx.add_exclusive(stage, slow_attacked);
		ctx.add_system(stage, thump_objects);
	}
}
