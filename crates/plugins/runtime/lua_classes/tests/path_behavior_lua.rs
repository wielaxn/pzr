//! The path-find behaviour of a character through the Lua class `PathFindBehavior2` (spec timed-actions TA26, player-locomotion PL-P1): the calls that give the
//! character a walk, the answer of `update`, `cancel` and `reset`, the target the behaviour keeps, and what the character itself says about its path.

mod sim_lua;

use pz_actors::{PathGoal, PathProgress, PathTarget};
use pz_entities::hecs::Entity;
use pz_lua::Value;
use sim_lua::{Engine, Inputs, engine};

fn started() -> Engine {
	engine(&Inputs::without_items()).expect("the engine starts")
}

fn text_of(value: &Value) -> String {
	match value {
		Value::Number(n) => n.to_string(),
		Value::Bool(flag) => flag.to_string(),
		Value::Nil => "nil".to_owned(),
		other => other.as_text().unwrap_or_default(),
	}
}

fn run(body: &str) -> Vec<String> {
	let engine = started();
	engine
		.lua
		.eval(
			&format!("local p = IsoPlayer.new(getCell(), SurvivorFactory.CreateSurvivor(), 10, 10, 0)\nlocal pf = p:getPathFindBehavior2()\n{body}"),
			"=path-behaviour",
		)
		.unwrap_or_else(|e| panic!("{e}"))
		.iter()
		.map(text_of)
		.collect()
}

#[test]
fn a_character_with_no_walk_says_it_walks_nowhere_and_its_update_fails() {
	let r = run("return pf:isGoalNone(), p:hasPath(), tostring(pf:update()), pf:getIsCancelled(), pf:getPathLength()");
	assert_eq!(r, ["true", "false", "Failed", "false", "0"]);
}

#[test]
fn a_walk_to_a_place_keeps_the_middle_of_its_square_as_the_target_and_works_until_the_follower_answers() {
	let r = run(
		"pf:pathToLocation(14, 12, 0)
		return pf:isGoalLocation(), pf:isGoalCharacter(), pf:getTargetX(), pf:getTargetY(), pf:getTargetZ(), tostring(pf:update()), p:hasPath(), pf:shouldBeMoving()",
	);
	assert_eq!(r, ["true", "false", "14.5", "12.5", "0", "Working", "true", "true"]);
}

#[test]
fn the_answers_are_the_behaviours_result_members() {
	let engine = started();
	let r: Vec<String> = engine
		.lua
		.eval(
			"local p = IsoPlayer.new(getCell(), SurvivorFactory.CreateSurvivor(), 10, 10, 0)
			 local pf = p:getPathFindBehavior2()
			 pf:pathToLocation(14, 12, 0)
			 return pf:update() == BehaviorResult.Working, pf:update() == BehaviorResult.Succeeded, tostring(BehaviorResult.Failed)",
			"=path-behaviour",
		)
		.expect("the chunk runs")
		.iter()
		.map(text_of)
		.collect();
	assert_eq!(r, ["true", "false", "Failed"]);
}

#[test]
fn cancel_ends_the_walk_and_a_cleared_path_forgets_it() {
	let r = run(
		"pf:pathToLocation(14, 12, 0)
		pf:cancel()
		local cancelled, has, answer = pf:getIsCancelled(), p:hasPath(), tostring(pf:update())
		p:setPath2(nil)
		return cancelled, has, answer, pf:isGoalNone()",
	);
	assert_eq!(r, ["true", "false", "Failed", "true"]);
}

#[test]
fn reset_forgets_the_walk_and_a_new_walk_replaces_the_old() {
	let r = run(
		"pf:pathToLocation(14, 12, 0)
		pf:pathToLocation(20, 8, 0)
		local replaced = pf:getTargetX() .. ',' .. pf:getTargetY()
		pf:reset()
		return replaced, pf:isGoalNone()",
	);
	assert_eq!(r, ["20.5,8.5", "true"]);
}

#[test]
fn the_follower_writes_its_answer_into_the_goal_and_update_reads_it() {
	let engine = started();
	engine
		.lua
		.eval(
			"P = IsoPlayer.new(getCell(), SurvivorFactory.CreateSurvivor(), 10, 10, 0)
			 P:getPathFindBehavior2():pathToLocation(14, 12, 0)",
			"=path-behaviour",
		)
		.expect("the chunk runs");
	let (player, goal) = {
		let world = engine.world.borrow();
		let mut query = world.runner.world.query::<(Entity, &PathGoal)>();
		let (entity, goal) = query.iter().next().map(|(e, g)| (e, *g)).expect("a walk");
		(entity, goal)
	};
	assert_eq!(goal.target, PathTarget::Location { x: 14.0, y: 12.0, z: 0 });
	assert!(!goal.asked, "the follower has not asked for the route yet");
	for (progress, word) in [(PathProgress::Succeeded, "Succeeded"), (PathProgress::Failed, "Failed")] {
		engine
			.world
			.borrow_mut()
			.change_part(player, |goal: &mut PathGoal| goal.progress = progress)
			.expect("the goal is there");
		let answer = engine.lua.eval("return tostring(P:getPathFindBehavior2():update())", "=path-behaviour").expect("the chunk runs");
		assert_eq!(text_of(&answer[0]), word);
	}
}
