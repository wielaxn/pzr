//! The members of `IsoObject` that name its containers, and the making of an object by sprite name (spec: containers-moveables.md C1 to C4,
//! world-containers.md WC1 to WC3).
//!
//! An object a script made by name (`IsoObject.getNew`) has the containers its sprite makes; the item of a world item object that is a bag offers its own
//! inner container (WC3). Every other object has none.

use pz_items::inventory::{ContainerId, ObjectContainerMake, SpriteContainerFacts};
use pz_lua::{Exception, Return};
use pz_world::ObjectKind;
use pz_world::objects::{ContainerSpec, container_clicked_on, containers_of_sprite};

use crate::support::builder::{ClassBuilder, Ctx};
use crate::support::host::fail;
use crate::support::map_squares::shown_sprite_name;
use crate::support::params::{BOOLEAN, FLOAT, INT, TEXT, class, nothing};
use crate::support::target::Target;

/// `IsoObject.getNew(square, spriteName, name, flag)`: an object standing for the sprite of that name, with no containers until they are asked for.
pub fn constructors(b: ClassBuilder) -> ClassBuilder {
	b.static_fn("getNew", &[class("IsoGridSquare"), TEXT, TEXT, BOOLEAN], "IsoObject", |c| {
		let square = match c.target_arg(0)? {
			Some(Target::Square(square)) => Some(square),
			Some(_) => return Err(fail("argument 1 is not a square")),
			None => None,
		};
		let sprite = c.host.client().sprites.borrow_mut().number_of(c.text(1)?);
		let made = c.host.object_book().make(sprite, square);
		let world = c.host.world()?;
		Ok(c.host.object(&world, Target::Object(made)))
	})
}

/// The container members of `IsoObject`.
pub fn container_members(b: ClassBuilder) -> ClassBuilder {
	b.method("createContainersFromSpriteProperties", &[], "void", |c| {
		if let Target::Object(object) = c.this()? {
			make_containers_of_sprite(c, object)?;
		}
		nothing()
	})
	.method("getContainerCount", &[], "int", |c| {
		Ok(Return::Int(containers_of_this(c)?.len() as i64))
	})
	.method("getContainer", &[], "ItemContainer", |c| {
		container_or_nil(c, containers_of_this(c)?.first().copied())
	})
	.method("getContainerByIndex", &[INT], "ItemContainer", |c| {
		let at = usize::try_from(c.int32(0)).ok();
		container_or_nil(c, at.and_then(|at| containers_of_this(c).ok()?.get(at).copied()))
	})
	.method("getContainerClickedOn", &[FLOAT, FLOAT], "ItemContainer", |c| {
		let containers = containers_of_this(c)?;
		let picked = container_clicked_on_this(c, containers.len())?;
		container_or_nil(c, containers.get(picked).copied())
	})
	.method("setContainer", &[class("ItemContainer")], "void", |c| {
		let (Target::Object(object), container) = (c.this()?, this_container_arg(c)?) else {
			return nothing();
		};
		c.host.object_book().set_containers(object, vec![container]);
		let square = c.host.object_book().square_of(object);
		c.host.container_places().record(container, Some(Target::Object(object)), square);
		nothing()
	})
}

/// The members of an object made by name that say what sprite and square it has.
pub fn identity_members(b: ClassBuilder) -> ClassBuilder {
	b.method("getSpriteName", &[], "String", |c| match c.this()? {
		Target::Object(object) => {
			if let Some(place) = c.host.object_book().map_place_of(object)
				&& let Some(name) = shown_sprite_name(c.host, place.square, place.index)
			{
				return Ok(Return::Text(name));
			}
			let sprite =
				c.host.object_book().sprite_of(object).ok_or_else(|| fail("no such object"))?;
			let sprites = c.host.client().sprites.borrow();
			let name = sprites.get(sprite).map(|entry| entry.name.clone());
			Ok(name.map_or(Return::Null, Return::Text))
		}
		_ => Ok(Return::Null),
	})
	.method("getObjectIndex", &[], "int", |c| Ok(Return::Int(object_index(c)?)))
	.method("getX", &[], "float", |c| Ok(Return::Float(object_place(c)?[0] as f32)))
	.method("getY", &[], "float", |c| Ok(Return::Float(object_place(c)?[1] as f32)))
	.method("getZ", &[], "float", |c| Ok(Return::Float(object_place(c)?[2] as f32)))
	.method("getSquare", &[], "IsoGridSquare", |c| match c.this()? {
		Target::Object(object) => {
			let square = c.host.object_book().square_of(object);
			match square {
				Some(square) => {
					let world = c.host.world()?;
					Ok(c.host.object(&world, Target::Square(square)))
				}
				None => Ok(Return::Null),
			}
		}
		_ => Ok(Return::Null),
	})
}

/// The place of a map object in its square's list, or -1 when it is not there any more (a tree that fell, an object a script made and never placed). A door or a window
/// that shows its other picture is still the same object; anything else is gone when another picture stands at its place.
fn object_index(c: &Ctx<'_, '_>) -> Result<i64, Exception> {
	let Target::Object(object) = c.this()? else {
		return Ok(-1);
	};
	let book = c.host.object_book();
	let Some(place) = book.map_place_of(object) else {
		return Ok(-1);
	};
	let Some(shown) = shown_sprite_name(c.host, place.square, place.index) else {
		return Ok(-1);
	};
	let changes_picture = matches!(place.kind, ObjectKind::Door | ObjectKind::Window);
	let made = book.sprite_of(object).and_then(|sprite| c.host.client().sprites.borrow().get(sprite).map(|entry| entry.name.clone()));
	let still_there = changes_picture || made.as_deref() == Some(shown.as_str());
	Ok(if still_there { place.index as i64 } else { -1 })
}

/// Where an object is: a map object has the coordinates of its square (measured, `inv_dist_proper`), anything else the place the host holds for it.
fn object_place(c: &Ctx<'_, '_>) -> Result<[f64; 3], Exception> {
	let this = c.this()?;
	if let Target::Object(object) = this
		&& let Some(square) = c.host.object_book().square_of(object)
	{
		return Ok([f64::from(square.x), f64::from(square.y), f64::from(square.z)]);
	}
	Ok(c.host.position(this))
}

fn this_container_arg(c: &Ctx<'_, '_>) -> Result<ContainerId, Exception> {
	match c.target_arg(0)? {
		Some(Target::Container(container)) => Ok(container),
		_ => Err(fail("argument 1 is not an item container")),
	}
}

/// The containers of the object the call was made on, in index order.
fn containers_of_this(c: &Ctx<'_, '_>) -> Result<Vec<ContainerId>, Exception> {
	Ok(match c.this()? {
		Target::Object(object) => c.host.object_book().containers_of(object),
		Target::WorldItem(item) => {
			c.host.world()?.items().item(item).inner_container().into_iter().collect()
		}
		Target::DeadBody(body) => c
			.host
			.world()?
			.items()
			.dead_body(body)
			.map(|(_, body)| body.container)
			.into_iter()
			.collect(),
		_ => Vec::new(),
	})
}

fn container_or_nil(
	c: &Ctx<'_, '_>,
	container: Option<ContainerId>,
) -> Result<Return, Exception> {
	match container {
		Some(container) => {
			let world = c.host.world()?;
			Ok(c.host.object(&world, Target::Container(container)))
		}
		None => Ok(Return::Null),
	}
}

/// WC2: the index of the container a click at the screen point picks. An object whose picture the picker has not placed answers its first container.
// pzr:dev D432 the picker does not place an object's picture yet, so a click picks the first container
fn container_clicked_on_this(
	c: &Ctx<'_, '_>,
	container_count: usize,
) -> Result<usize, Exception> {
	let picture = match c.this()? {
		Target::Object(object) => c.host.object_book().picture_box_of(object),
		_ => None,
	};
	Ok(picture.map_or(0, |picture| {
		container_clicked_on(container_count, c.float32(1) - picture.top, picture.height)
	}))
}

/// C1 to C4: gives the object the containers its sprite makes, in place of any it had.
pub fn make_containers_of_sprite(
	c: &Ctx<'_, '_>,
	object: u32,
) -> Result<(), Exception> {
	let specs = specs_of_sprite(c, object)?;
	let square = c.host.object_book().square_of(object);
	let mut made = Vec::with_capacity(specs.len());
	for spec in specs {
		let container = c.host.world_mut()?.items_mut().add_object_container(make_of(spec));
		c.host.container_places().record(container, Some(Target::Object(object)), square);
		made.push(container);
	}
	c.host.object_book().set_containers(object, made);
	Ok(())
}

fn specs_of_sprite(
	c: &Ctx<'_, '_>,
	object: u32,
) -> Result<Vec<ContainerSpec>, Exception> {
	let sprite = c.host.object_book().sprite_of(object).ok_or_else(|| fail("no such object"))?;
	let sprites = c.host.client().sprites.borrow();
	let properties = &sprites.get(sprite).ok_or_else(|| fail("no such sprite"))?.properties;
	let container_type =
		properties.get("container").map(String::as_str).filter(|kind| !kind.is_empty());
	Ok(containers_of_sprite(container_type, |name| properties.get(name).map(String::as_str)))
}

fn make_of(spec: ContainerSpec) -> ObjectContainerMake {
	ObjectContainerMake {
		kind: spec.kind,
		capacity: spec.capacity,
		fridge: spec.fridge,
		freezer: spec.freezer,
		facts: SpriteContainerFacts {
			put_sound: spec.put_sound,
			take_sound: spec.take_sound,
			open_sound: spec.open_sound,
			close_sound: spec.close_sound,
			position: spec.position,
			freezer_position: spec.freezer_position,
		},
	}
}
