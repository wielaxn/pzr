//! Clock stage, first of the update: the reports of the last update's attack are gone; the Lua host has fired their events in its Net stage.

use pz_actors::AttackReports;
use pz_entities::ResMut;

/// Empties the list of attack reports, so that a game with no Lua host to take them does not keep them.
pub fn clear_attack_reports(mut reports: ResMut<AttackReports>) {
	reports.0.clear();
}
