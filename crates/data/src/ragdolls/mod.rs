//! Ragdoll scripts and physics hit reaction scripts (spec `spec/data/ragdolls.md`).
//!
//! Neither kind has a Lua view of its values: Lua sees only the script object, and only for scripts that are in
//! the game's table. The values go to the physics, so the catalog keeps them as four lists of records (G9) and the
//! hit reaction list (P3), in the order the game fills them (G10).
//!
//! [`RagdollReader`] and [`HitReactionReader`] are fed module by module like every script reader; their
//! `finish` gives [`RagdollCatalog`] and [`HitReactionCatalog`].

mod definitions;
mod hit_reaction;
mod records;
#[cfg(test)]
mod tests;
mod values;

pub use hit_reaction::{
    BODY_PART_COUNT, DEFAULT_FORWARD_IMPULSE, DEFAULT_UPWARD_IMPULSE, HitBy, HitReactionRecord,
    HitReactionValues, HitSource, impulses_for,
};
pub use records::{
    AnchorRecord, BodyDynamicsRecord, BodyPartInfoRecord, ConstraintRecord, Record, Route, route_of,
};

use crate::items::ItemCatalog;
use crate::script::{Block, DefinitionOrigin, Identity, LoadProblem, ScriptObject, ScriptSwitches};
use definitions::{CollectedScript, Collector, read_entries};

/// The block kind words.
const RAGDOLL_KIND: &str = "ragdoll";
const HIT_REACTION_KIND: &str = "physicsHitReaction";

/// A script that is in the game's table (G2, G3): found by name, with the base getters.
#[derive(Debug, Clone)]
pub struct TableScript {
    pub identity: Identity,
    pub switches: ScriptSwitches,
}

impl ScriptObject for TableScript {
    fn identity(&self) -> &Identity {
        &self.identity
    }
    fn identity_mut(&mut self) -> &mut Identity {
        &mut self.identity
    }
    fn switches(&self) -> ScriptSwitches {
        self.switches
    }
}

/// The ragdoll scripts in the table and the four lists of records (G9, G10).
#[derive(Debug, Clone, Default)]
pub struct RagdollCatalog {
    /// G2, G3: the scripts a lookup by name finds, in visiting order.
    pub table: Vec<TableScript>,
    pub constraints: Vec<ConstraintRecord>,
    pub anchors: Vec<AnchorRecord>,
    pub body_part_infos: Vec<BodyPartInfoRecord>,
    pub body_dynamics: Vec<BodyDynamicsRecord>,
    pub problems: Vec<LoadProblem>,
}

impl RagdollCatalog {
    /// G2: `getRagdollScript(name)`; a name may carry a module prefix.
    pub fn script(&self, name: &str) -> Option<&TableScript> {
        find_script(&self.table, name)
    }
}

/// The hit reaction scripts in the table and the global record list (P3).
#[derive(Debug, Clone, Default)]
pub struct HitReactionCatalog {
    pub table: Vec<TableScript>,
    pub records: Vec<HitReactionRecord>,
    pub problems: Vec<LoadProblem>,
}

impl HitReactionCatalog {
    /// G2: `getPhysicsHitReactionScript(name)`.
    pub fn script(&self, name: &str) -> Option<&TableScript> {
        find_script(&self.table, name)
    }

    /// P4: the forward and upward impulse of a body part.
    pub fn impulses(&self, hit_by: HitBy<'_>, body_part: usize) -> (f32, f32) {
        impulses_for(&self.records, hit_by, body_part)
    }
}

/// G2: by name, or by `<module>.<name>`.
fn find_script<'t>(table: &'t [TableScript], name: &str) -> Option<&'t TableScript> {
    table
        .iter()
        .find(|s| s.identity.name == name || s.identity.full_name() == name)
}

fn table_of<R>(scripts: &[CollectedScript<R>]) -> Vec<TableScript> {
    scripts
        .iter()
        .filter(|s| s.is_in_table())
        .map(|s| TableScript {
            identity: s.identity.clone(),
            switches: s.switches,
        })
        .collect()
}

/// G5, G6: reads one ragdoll definition; the route is decided by the script name. A name with no route reads
/// nothing (its entries are not even checked) and adds no record.
fn read_ragdoll(
    name: &str,
    text: &str,
    switches: &mut ScriptSwitches,
) -> Result<Option<Record>, String> {
    let mut record = route_of(name).map(Record::empty);
    read_entries(text, switches, |key, value| match record.as_mut() {
        Some(record) => record.apply(key, value),
        None => Ok(()),
    })?;
    Ok(record)
}

/// Reads `ragdoll` blocks.
pub struct RagdollReader {
    collector: Collector<Option<Record>>,
}

impl Default for RagdollReader {
    fn default() -> Self {
        RagdollReader {
            collector: Collector::new(RAGDOLL_KIND),
        }
    }
}

impl RagdollReader {
    pub fn read_module(&mut self, module: &Block<'_>, origin: DefinitionOrigin<'_>) {
        self.collector.read_module(module, origin, read_ragdoll);
    }

    pub fn finish(self) -> RagdollCatalog {
        let (scripts, problems) = self.collector.finish();
        let mut catalog = RagdollCatalog {
            table: table_of(&scripts),
            problems,
            ..RagdollCatalog::default()
        };
        for record in scripts.iter().flat_map(|s| s.records.iter().flatten()) {
            match *record {
                Record::Constraint(r) => catalog.constraints.push(r),
                Record::Anchor(r) => catalog.anchors.push(r),
                Record::BodyPartInfo(r) => catalog.body_part_infos.push(r),
                Record::BodyDynamics(r) => catalog.body_dynamics.push(r),
            }
        }
        catalog
    }
}

/// Reads `physicsHitReaction` blocks.
pub struct HitReactionReader {
    collector: Collector<hit_reaction::HitReactionValues>,
}

impl Default for HitReactionReader {
    fn default() -> Self {
        HitReactionReader {
            collector: Collector::new(HIT_REACTION_KIND),
        }
    }
}

impl HitReactionReader {
    pub fn read_module(&mut self, module: &Block<'_>, origin: DefinitionOrigin<'_>) {
        self.collector
            .read_module(module, origin, |_, text, switches| {
                hit_reaction::read_values(text, switches)
            });
    }

    /// P2: the items are known by now, so each block can say what it is about.
    pub fn finish(self, items: &ItemCatalog) -> HitReactionCatalog {
        let (scripts, problems) = self.collector.finish();
        let records = scripts
            .iter()
            .flat_map(|script| {
                let source =
                    hit_reaction::source_of(&script.identity.module, &script.identity.name, items);
                script.records.iter().map(move |values| HitReactionRecord {
                    source: source.clone(),
                    values: *values,
                })
            })
            .collect();
        HitReactionCatalog {
            table: table_of(&scripts),
            records,
            problems,
        }
    }
}
