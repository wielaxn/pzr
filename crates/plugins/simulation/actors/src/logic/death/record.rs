//! A character's death: whether it is dead, who killed it and how far the kill and the death calls have run (spec player-death PE3, PE5).

use pz_entities::hecs::Entity;

/// How many updates a dead character may wait for its death animation to bring it to the floor before its body is made anyway.
pub const MOST_UPDATES_BEFORE_THE_BODY: u32 = 600;

/// The death of a character. A character is dead as soon as its overall health is 0; the kill call runs once at that moment, the death call (the
/// body) once when the character lies on the floor.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct DeathRecord {
	/// The dead test every reader uses.
	pub dead: bool,
	/// The zombie or character that last wounded this one: the killer once it dies.
	pub attacked_by: Option<Entity>,
	pub killer: Option<Entity>,
	/// The kill call has run (`isOnKillDone`).
	pub kill_done: bool,
	/// The death call has run and the body exists (`isOnDeathDone`).
	pub death_done: bool,
	/// The character lies on the floor: the death call may run.
	pub lying: bool,
	/// The updates since the kill call.
	pub updates_dead: u32,
	/// A crowd dragged the character down: its death clip runs and ends in the kill (player-danger DG10).
	pub dragged_down: bool,
}

impl DeathRecord {
	/// PE3 (1): the kill call: the killer is stored and the character is dead. It runs once.
	pub fn kill(&mut self) -> bool {
		if self.kill_done {
			return false;
		}
		self.kill_done = true;
		self.dead = true;
		self.killer = self.attacked_by;
		true
	}

	/// The body is due: the character is dead and lies on the floor, or has waited long enough, and no body was made yet (PE5).
	pub fn body_is_due(&self) -> bool {
		self.dead
			&& !self.death_done
			&& (self.lying || self.updates_dead >= MOST_UPDATES_BEFORE_THE_BODY)
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	// spec PE3: the kill call runs once; the killer is the last attacker.
	#[test]
	fn the_kill_call_runs_once() {
		let mut record = DeathRecord::default();
		assert!(record.kill());
		assert!(record.dead && record.kill_done);
		assert!(!record.kill());
	}

	// spec PE5: the body is made once the character lies on the floor.
	#[test]
	fn the_body_waits_for_the_floor() {
		let mut record = DeathRecord::default();
		record.kill();
		assert!(!record.body_is_due());
		record.lying = true;
		assert!(record.body_is_due());
		record.death_done = true;
		assert!(!record.body_is_due());
	}
}
