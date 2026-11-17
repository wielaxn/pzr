//! The engine actions of a game, by name: each holds the engine's numbers and flags and the Lua table the shipped action class built it from.

use std::collections::{HashMap, HashSet};

use pz_actors::{ActionId, ActionSettings, EngineAction};
use pz_entities::hecs::Entity;
use pz_lua::{HandleBits, Table, Value};

/// One engine action and the Lua object it drives.
struct Entry {
	action: EngineAction,
	/// The character the action was made for: the one its animation calls and body calls are about.
	character: Entity,
	/// The Lua object of the action. Dropped once the action has left its character's stack for good, so the book does not keep finished
	/// actions (and what they refer to) alive.
	table: Option<Table>,
}

/// The engine actions that were made, and the per-character facts the action classes keep with the character.
#[derive(Default)]
pub struct TimedActionBook {
	entries: Vec<Entry>,
	/// The action each character's interact key kept for the Lua to start again (spec player-interaction PI2), with the engine action it is.
	retrigger: HashMap<Entity, (Value, Option<ActionId>)>,
	farming: HashSet<Entity>,
	stack_lists: HashMap<Entity, HandleBits>,
}

impl TimedActionBook {
	/// Makes the engine action of a Lua table, for a character.
	pub fn add(
		&mut self,
		table: Table,
		settings: ActionSettings,
		character: Entity,
	) -> ActionId {
		self.entries.push(Entry {
			action: EngineAction::new(settings),
			character,
			table: Some(table),
		});
		ActionId(self.entries.len() as u32 - 1)
	}

	/// The character the action was made for.
	pub fn character_of(
		&self,
		id: ActionId,
	) -> Entity {
		self.entries[id.0 as usize].character
	}

	pub fn exists(
		&self,
		id: ActionId,
	) -> bool {
		(id.0 as usize) < self.entries.len()
	}

	pub fn action(
		&self,
		id: ActionId,
	) -> &EngineAction {
		&self.entries[id.0 as usize].action
	}

	pub fn action_mut(
		&mut self,
		id: ActionId,
	) -> &mut EngineAction {
		&mut self.entries[id.0 as usize].action
	}

	/// The Lua object of the action, while it still has one.
	pub fn table(
		&self,
		id: ActionId,
	) -> Option<Table> {
		self.entries[id.0 as usize].table.clone()
	}

	// pzr:dev D356 a finished action's Lua table is dropped, so `getTable()` of its engine object answers nil afterwards (except while a retrigger slot holds the action)
	/// The action has left the stack for good: its Lua object is not kept any more.
	pub fn release_table(
		&mut self,
		id: ActionId,
	) {
		if self.holds_retrigger(id) {
			return;
		}
		self.entries[id.0 as usize].table = None;
	}

	/// Whether a character's retrigger slot holds the action: its Lua object stays for the Lua to start again (spec action-animations AA-W2).
	fn holds_retrigger(
		&self,
		id: ActionId,
	) -> bool {
		self.retrigger.values().any(|(_, held)| *held == Some(id))
	}

	/// `setTimedActionToRetrigger`: the Lua action to queue again, or nil. Answers the engine action the slot held before, when it held one.
	pub fn set_retrigger(
		&mut self,
		character: Entity,
		action: Value,
		id: Option<ActionId>,
	) -> Option<ActionId> {
		let before = match action {
			Value::Nil => self.retrigger.remove(&character),
			action => self.retrigger.insert(character, (action, id)),
		};
		before.and_then(|(_, held)| held)
	}

	pub fn retrigger(
		&self,
		character: Entity,
	) -> Value {
		self.retrigger.get(&character).map_or(Value::Nil, |(action, _)| action.clone())
	}

	pub fn set_farming(
		&mut self,
		character: Entity,
		farming: bool,
	) {
		if farming {
			self.farming.insert(character);
		} else {
			self.farming.remove(&character);
		}
	}

	pub fn is_farming(
		&self,
		character: Entity,
	) -> bool {
		self.farming.contains(&character)
	}

	/// The list object `getCharacterActions()` gave for the character, once it was made.
	pub fn stack_list_of(
		&self,
		character: Entity,
	) -> Option<HandleBits> {
		self.stack_lists.get(&character).copied()
	}

	pub fn set_stack_list(
		&mut self,
		character: Entity,
		list: HandleBits,
	) {
		self.stack_lists.insert(character, list);
	}
}
