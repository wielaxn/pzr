//! Rust port of eldritch engine (C++) by its author, Apache-2.0. Throwaway spike, not the core.
//!
//! Dense component ids in registration order, with the layout and drop function of each type.

use std::alloc::Layout;
use std::any::TypeId;
use std::collections::HashMap;
use std::hash::{BuildHasherDefault, Hasher};

/// What a type needs to live in a column.
pub trait Component: 'static + Send + Sync {}
impl<T: 'static + Send + Sync> Component for T {}

/// Dense component id (registration order; never persisted).
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Debug)]
pub struct ComponentId(pub u32);

/// A type's size, alignment and destructor, in a form the store can keep without the type.
#[derive(Clone, Copy)]
pub struct TypeInfo {
	pub type_id: TypeId,
	pub name: &'static str,
	pub layout: Layout,
	pub drop: Option<unsafe fn(*mut u8)>,
}

unsafe fn drop_in_place_erased<T>(p: *mut u8) {
	// Safety: only called by the store on a pointer to a live, aligned `T`.
	unsafe { std::ptr::drop_in_place(p.cast::<T>()) }
}

impl TypeInfo {
	pub fn of<T: Component>() -> Self {
		Self {
			type_id: TypeId::of::<T>(),
			name: std::any::type_name::<T>(),
			layout: Layout::new::<T>(),
			drop: std::mem::needs_drop::<T>()
				.then_some(drop_in_place_erased::<T> as unsafe fn(*mut u8)),
		}
	}
}

/// A `TypeId` is already a hash; use it as it is.
#[derive(Default)]
pub struct TypeIdHasher(u64);

impl Hasher for TypeIdHasher {
	fn finish(&self) -> u64 {
		self.0
	}
	fn write(&mut self, bytes: &[u8]) {
		for &b in bytes {
			self.0 = (self.0 << 8) | u64::from(b);
		}
	}
	fn write_u32(&mut self, v: u32) {
		self.0 = u64::from(v).wrapping_mul(0x9E37_79B9_7F4A_7C15);
	}
	fn write_u64(&mut self, v: u64) {
		self.0 = v;
	}
	fn write_u128(&mut self, v: u128) {
		self.0 = v as u64;
	}
}

/// A hash map for keys that are already well mixed or small ids.
pub type FastMap<K, V> = HashMap<K, V, BuildHasherDefault<TypeIdHasher>>;
pub type TypeIdMap<V> = FastMap<TypeId, V>;

/// All component types seen so far.
#[derive(Default)]
pub struct Registry {
	by_type: TypeIdMap<ComponentId>,
	infos: Vec<TypeInfo>,
}

impl Registry {
	/// The id of `T`, registering it when new.
	pub fn register<T: Component>(&mut self) -> ComponentId {
		self.register_info(TypeInfo::of::<T>())
	}

	pub fn register_info(&mut self, info: TypeInfo) -> ComponentId {
		if let Some(&id) = self.by_type.get(&info.type_id) {
			return id;
		}
		let id = ComponentId(self.infos.len() as u32);
		self.by_type.insert(info.type_id, id);
		self.infos.push(info);
		id
	}

	/// The id of `T` if some entity could have it.
	pub fn get<T: Component>(&self) -> Option<ComponentId> {
		self.by_type.get(&TypeId::of::<T>()).copied()
	}

	pub fn get_by_type(&self, type_id: TypeId) -> Option<ComponentId> {
		self.by_type.get(&type_id).copied()
	}

	pub fn info(&self, id: ComponentId) -> &TypeInfo {
		&self.infos[id.0 as usize]
	}

	pub fn len(&self) -> usize {
		self.infos.len()
	}
}
