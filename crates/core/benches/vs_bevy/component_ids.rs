//! Component ids for generated access. A generated system declares reads and writes of numbered components and channels; bevy takes access
//! from component ids, and making a component of a type chosen at run time needs `unsafe`, which this crate forbids. So the types are made
//! at compile time: `Slot<P>` for every path `P` of nine bits, 512 types, registered in a fixed order that numbers them 0 to 511.

use std::marker::PhantomData;

use bevy_ecs::component::ComponentId;
use bevy_ecs::prelude::{Component, World};

/// How many ids `register_ids` makes: two to the power of the tree's depth.
pub const ID_COUNT: usize = 512;

#[derive(Component)]
struct Slot<P: Send + Sync + 'static>(#[allow(dead_code)] PhantomData<fn() -> P>);

struct Zero;
struct One;
struct Leaf;
struct Branch<Below>(PhantomData<Below>);

trait Enumerate<P> {
	fn register(
		world: &mut World,
		ids: &mut Vec<ComponentId>,
	);
}

impl<P: Send + Sync + 'static> Enumerate<P> for Leaf {
	fn register(
		world: &mut World,
		ids: &mut Vec<ComponentId>,
	) {
		ids.push(world.register_component::<Slot<P>>());
	}
}

impl<P, Below> Enumerate<P> for Branch<Below>
where
	P: Send + Sync + 'static,
	Below: Enumerate<(P, Zero)> + Enumerate<(P, One)>,
{
	fn register(
		world: &mut World,
		ids: &mut Vec<ComponentId>,
	) {
		<Below as Enumerate<(P, Zero)>>::register(world, ids);
		<Below as Enumerate<(P, One)>>::register(world, ids);
	}
}

type Depth3<T> = Branch<Branch<Branch<T>>>;
type Depth9 = Depth3<Depth3<Depth3<Leaf>>>;

/// Registers the 512 component types in `world` and returns their ids, in a fixed order.
pub fn register_ids(world: &mut World) -> Vec<ComponentId> {
	let mut ids = Vec::with_capacity(ID_COUNT);
	<Depth9 as Enumerate<()>>::register(world, &mut ids);
	ids
}
