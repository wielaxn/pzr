//! The dead bodies lying on squares as Lua sees them: the list a square gives (`getStaticMovingObjects`), the global that makes a body, and the members
//! of a body (spec: world-containers.md WC3, WC5, WC24).
//!
//! A body is the engine's placeholder: it has the container of its clothes (empty), a sex and a place, and no picture, clothes or death time.

use pz_items::inventory::{BodyId, BodyMake, DeadBody};
use pz_lua::{Exception, Return, Value};

use crate::support::builder::{ClassBuilder, Ctx};
use crate::support::character_events::object_value;
use crate::support::floor_members::floor_square;
use crate::support::host::fail;
use crate::support::params::{INT, class, nothing};
use crate::support::target::{Square, Target};

/// The class name of the lists the host makes.
const LIST_CLASS: &str = "ArrayList";

/// `getStaticMovingObjects`: the dead bodies on the square, in the order they were made.
pub fn static_moving_objects(
	c: &Ctx<'_, '_>,
	square: Square,
) -> Result<Return, Exception> {
	let bodies = c.host.world()?.items().dead_bodies(floor_square(square));
	let values = bodies
		.into_iter()
		.map(|body| object_value(c, Target::DeadBody(body.id)))
		.collect::<Result<Vec<Value>, Exception>>()?;
	Ok(c.host.client().lists.make(LIST_CLASS, values))
}

/// The global `createRandomDeadBody(square, count)`: a body of a woman or a man, drawn from the engine's stream, lies on the square with an empty explored container.
// pzr:dev D435 a body made by `createRandomDeadBody` has no clothes, no picture and no death time: it is a place with an empty container, a sex and a square
pub fn dead_body_functions(b: ClassBuilder) -> ClassBuilder {
	b.static_fn("createRandomDeadBody", &[class("IsoGridSquare"), INT], "IsoDeadBody", |c| {
		let Some(Target::Square(square)) = c.target_arg(0)? else {
			return Ok(Return::Null);
		};
		let female = c.host.next_fraction() < 0.5;
		let body = c.host.world_mut()?.items_mut().add_dead_body(
			floor_square(square),
			BodyMake {
				female,
				animal: false,
				explored: true,
			},
		);
		c.host.container_places().record(
			body.container,
			Some(Target::DeadBody(body.id)),
			Some(square),
		);
		let world = c.host.world()?;
		Ok(c.host.object(&world, Target::DeadBody(body.id)))
	})
}

/// The members of `IsoDeadBody`.
pub fn dead_body_class_members(b: ClassBuilder) -> ClassBuilder {
	b.method("getSquare", &[], "IsoGridSquare", |c| {
		let id = body_id(c)?;
		let world = c.host.world()?;
		let Some((square, _)) = world.items().dead_body(id) else {
			return Ok(Return::Null);
		};
		let at = Square {
			x: square.x,
			y: square.y,
			z: square.z,
		};
		Ok(c.host.object(&world, Target::Square(at)))
	})
	.method("isFemale", &[], "boolean", |c| Ok(Return::Bool(this_body(c)?.female)))
	// player-death PE6: the body of a dead player is a player's, no zombie's, and reads the reanimation time it was given at the kill (-1 for none)
	.method("isPlayer", &[], "boolean", |c| Ok(Return::Bool(player_facts(c)?.is_some())))
	.method("isZombie", &[], "boolean", |_| Ok(Return::Bool(false)))
	.method("getReanimateTime", &[], "float", |c| {
		let facts = player_facts(c)?;
		Ok(Return::Float(facts.map_or(pz_actors::death::reanimation::NO_REANIMATION, |facts| facts.reanimate_time_hours)))
	})
	.method("isAnimal", &[], "boolean", |c| Ok(Return::Bool(this_body(c)?.animal)))
	.method("removeFromWorld", &[], "void", take_off_the_square)
	.method("removeFromSquare", &[], "void", take_off_the_square)
}

/// The facts of the body if it is a dead player's.
fn player_facts(c: &Ctx<'_, '_>) -> Result<Option<pz_actors::PlayerBodyFacts>, Exception> {
	let id = body_id(c)?;
	let world = c.host.world()?;
	let bodies = world.runner.resources.read::<pz_actors::PlayerBodies>();
	Ok(bodies.and_then(|bodies| bodies.facts(id)))
}

fn body_id(c: &Ctx<'_, '_>) -> Result<BodyId, Exception> {
	match c.this()? {
		Target::DeadBody(id) => Ok(id),
		_ => Err(fail("not a dead body")),
	}
}

fn this_body(c: &Ctx<'_, '_>) -> Result<DeadBody, Exception> {
	let id = body_id(c)?;
	let found = c.host.world()?.items().dead_body(id);
	found.map(|(_, body)| body).ok_or_else(|| fail("the body is not on a square"))
}

fn take_off_the_square(c: &Ctx<'_, '_>) -> Result<Return, Exception> {
	let id = body_id(c)?;
	c.host.world_mut()?.items_mut().remove_dead_body(id);
	nothing()
}
