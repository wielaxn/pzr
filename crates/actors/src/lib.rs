//! What every character shares: body and injuries, moodles, skills and traits, state machines and animation state.
//!
//! Implemented so far (spec `spec/sim/body-skills.md`): the body statistics and how they change every update
//! ([`stats`], [`body_rates`]), moodle levels ([`moodles`]), skills and experience ([`perks`], [`experience`]), the
//! traits those rules read ([`traits`]), the carrying capacity ([`carrying`]) and the body rates a Lua mod can change
//! ([`tunables`]). Everything here is plain data and
//! plain functions; the simulation owns the characters and calls these in its update order.
//!
//! Movement and combat (spec `spec/sim/movement-combat.md`): the injuries of the body parts ([`body_parts`]), the walk,
//! run and idle speed variables ([`movement`]), and the combat configuration, critical chance, jam chance and melee
//! damage ([`combat`]).
//!
//! How a character looks when it is created ([`looks`]): the clothes of an outfit and the hair, beard and hair colour
//! drawn for it (specs `spec/data/clothing-outfits.md`, `spec/data/hair-voice.md`).
//!
//! The traits a trait excludes once granted traits are counted ([`trait_exclusions`]) are worked out here from the
//! trait definitions `pz-data-characters` reads (spec `spec/data/character-definitions.md` C7).
//!
//! Where a character stands and which way it faces ([`placement`]).
//!
//! Not specified yet and so not here: temperature and clothing, sleep, the Bad Smell moodle, endurance recovery,
//! the pain, hypothermia, heavy load and windchill moodles.

pub mod body_parts;
pub mod body_rates;
pub mod carrying;
pub mod combat;
pub mod experience;
pub mod looks;
pub mod moodles;
pub mod movement;
pub mod perks;
pub mod placement;
pub mod stats;
pub mod trait_exclusions;
pub mod traits;
pub mod tunables;
