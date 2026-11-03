//! Ragdoll and physics hit reaction lines (spec ragdolls.md G2; README `ragdoll`, `physics_hit_reaction`): the Lua
//! view shows only the base getters, and only for scripts that are in the game's table.

use pz_data::LoadedScripts;
use pz_data::ragdolls::TableScript;

use super::{Props, identity_props, line};

pub fn lines(loaded: &LoadedScripts) -> Vec<String> {
    let ragdolls = table_lines("ragdoll", "Ragdoll", &loaded.ragdolls.table);
    let reactions = table_lines(
        "physics_hit_reaction",
        "PhysicsHitReaction",
        &loaded.hit_reactions.table,
    );
    ragdolls.chain(reactions).collect()
}

fn table_lines<'a>(
    kind: &'a str,
    object_type: &'a str,
    table: &'a [TableScript],
) -> impl Iterator<Item = String> + 'a {
    table.iter().enumerate().map(move |(order, script)| {
        let props = identity_props(&script.identity, object_type);
        line(kind, &script.identity.name, order, props, Props::new())
    })
}
