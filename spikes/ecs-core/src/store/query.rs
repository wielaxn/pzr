//! Rust port of eldritch engine (C++) by its author, Apache-2.0. Throwaway spike, not the core.
//!
//! Queries: what to fetch (`QueryData`), which entities (`QueryFilter`), the compiled form (`QueryState`
//! with its list of matching archetypes), the borrow that holds the column flags (`QueryBorrow`), and the
//! chunks (a row range of one page) that iteration and parallel batches are made of.

use std::marker::PhantomData;
use std::sync::atomic::Ordering;

use super::Store;
use super::archetype::Archetype;
use super::entity::Entity;
use super::registry::{Component, ComponentId, Registry, TypeInfo};

mod sealed {
	pub trait Sealed {}
	pub trait SealedFilter {}
}

/// A raw pointer that may cross threads. The store only hands these out inside a chunk whose lifetime
/// is tied to a checked borrow of the columns it points into.
#[derive(Clone, Copy)]
pub struct RawPtr(*mut u8);
// Safety: see the type comment; the pointees are `Component`s, which are `Send + Sync`.
unsafe impl Send for RawPtr {}
unsafe impl Sync for RawPtr {}

const MAX_ELEMS: usize = 8;
const ABSENT: u32 = u32::MAX;

/// What one element of a query asks of a component.
#[derive(Clone, Copy)]
pub enum Need {
	Entity,
	Read(TypeInfo),
	Write(TypeInfo),
	OptRead(TypeInfo),
	OptWrite(TypeInfo),
	Has(TypeInfo),
}

/// One element of a query tuple.
pub trait Fetch: sealed::Sealed {
	type Item<'w>;
	fn need() -> Need;
	/// # Safety
	/// `ptr` is the start of this element's column (or entity array) in a page, `row` is a live row, and
	/// the caller holds the borrow the element's access needs for `'w`; no other item aliases this cell.
	unsafe fn item<'w>(ptr: RawPtr, row: usize) -> Self::Item<'w>;
}

impl sealed::Sealed for Entity {}
impl Fetch for Entity {
	type Item<'w> = Entity;
	fn need() -> Need {
		Need::Entity
	}
	unsafe fn item<'w>(ptr: RawPtr, row: usize) -> Self::Item<'w> {
		// Safety: by the trait contract.
		unsafe { *ptr.0.cast::<Entity>().add(row) }
	}
}

impl<T: Component> sealed::Sealed for &T {}
impl<T: Component> Fetch for &T {
	type Item<'w> = &'w T;
	fn need() -> Need {
		Need::Read(TypeInfo::of::<T>())
	}
	unsafe fn item<'w>(ptr: RawPtr, row: usize) -> Self::Item<'w> {
		// Safety: by the trait contract.
		unsafe { &*ptr.0.cast::<T>().add(row) }
	}
}

impl<T: Component> sealed::Sealed for &mut T {}
impl<T: Component> Fetch for &mut T {
	type Item<'w> = &'w mut T;
	fn need() -> Need {
		Need::Write(TypeInfo::of::<T>())
	}
	unsafe fn item<'w>(ptr: RawPtr, row: usize) -> Self::Item<'w> {
		// Safety: by the trait contract.
		unsafe { &mut *ptr.0.cast::<T>().add(row) }
	}
}

impl<T: Component> sealed::Sealed for Option<&T> {}
impl<T: Component> Fetch for Option<&T> {
	type Item<'w> = Option<&'w T>;
	fn need() -> Need {
		Need::OptRead(TypeInfo::of::<T>())
	}
	unsafe fn item<'w>(ptr: RawPtr, row: usize) -> Self::Item<'w> {
		// Safety: by the trait contract; a null pointer means the column is absent.
		unsafe { (!ptr.0.is_null()).then(|| &*ptr.0.cast::<T>().add(row)) }
	}
}

impl<T: Component> sealed::Sealed for Option<&mut T> {}
impl<T: Component> Fetch for Option<&mut T> {
	type Item<'w> = Option<&'w mut T>;
	fn need() -> Need {
		Need::OptWrite(TypeInfo::of::<T>())
	}
	unsafe fn item<'w>(ptr: RawPtr, row: usize) -> Self::Item<'w> {
		// Safety: by the trait contract; a null pointer means the column is absent.
		unsafe { (!ptr.0.is_null()).then(|| &mut *ptr.0.cast::<T>().add(row)) }
	}
}

/// Whether the entity has `T`, without touching its data.
pub struct Has<T>(PhantomData<fn() -> T>);
impl<T: Component> sealed::Sealed for Has<T> {}
impl<T: Component> Fetch for Has<T> {
	type Item<'w> = bool;
	fn need() -> Need {
		Need::Has(TypeInfo::of::<T>())
	}
	unsafe fn item<'w>(ptr: RawPtr, _row: usize) -> Self::Item<'w> {
		!ptr.0.is_null()
	}
}

/// What a query returns for each entity: one `Fetch` or a tuple of up to eight.
pub trait QueryData: sealed::Sealed {
	type Item<'w>;
	fn needs() -> Vec<Need>;
	/// # Safety
	/// As `Fetch::item`, for every element; `ptrs` are in element order.
	unsafe fn items<'w>(ptrs: &[RawPtr; MAX_ELEMS], row: usize) -> Self::Item<'w>;
}

impl<F: Fetch> QueryData for F {
	type Item<'w> = F::Item<'w>;
	fn needs() -> Vec<Need> {
		vec![F::need()]
	}
	unsafe fn items<'w>(ptrs: &[RawPtr; MAX_ELEMS], row: usize) -> Self::Item<'w> {
		// Safety: by the trait contract.
		unsafe { F::item(ptrs[0], row) }
	}
}

macro_rules! tuple_query {
	($(($i:tt $F:ident)),+) => {
		impl<$($F: Fetch),+> sealed::Sealed for ($($F,)+) {}
		impl<$($F: Fetch),+> QueryData for ($($F,)+) {
			type Item<'w> = ($($F::Item<'w>,)+);
			fn needs() -> Vec<Need> {
				vec![$($F::need()),+]
			}
			unsafe fn items<'w>(ptrs: &[RawPtr; MAX_ELEMS], row: usize) -> Self::Item<'w> {
				// Safety: by the trait contract.
				unsafe { ($($F::item(ptrs[$i], row),)+) }
			}
		}
	};
}

tuple_query!((0 A));
tuple_query!((0 A), (1 B));
tuple_query!((0 A), (1 B), (2 C));
tuple_query!((0 A), (1 B), (2 C), (3 D));
tuple_query!((0 A), (1 B), (2 C), (3 D), (4 E));
tuple_query!((0 A), (1 B), (2 C), (3 D), (4 E), (5 F));
tuple_query!((0 A), (1 B), (2 C), (3 D), (4 E), (5 F), (6 G));
tuple_query!((0 A), (1 B), (2 C), (3 D), (4 E), (5 F), (6 G), (7 H));

// ---------------------------------------------------------------------------------------------------
// Filters

/// A compiled filter condition over component ids.
#[derive(Clone, Debug)]
pub enum Cond {
	Always,
	Never,
	With(ComponentId),
	Without(ComponentId),
	Added(ComponentId),
	Mutated(ComponentId),
	Removed(ComponentId),
	And(Vec<Cond>),
	Or(Vec<Cond>),
}

/// How a filter turns a type into a component id: reading the registry only, or registering.
pub type Resolver<'a> = &'a mut dyn FnMut(TypeInfo) -> Option<ComponentId>;

/// Which entities a query visits, besides the components it fetches.
pub trait QueryFilter: sealed::SealedFilter + 'static {
	/// True when the filter looks at change masks (the answer depends on the row).
	const ROW_LEVEL: bool = false;
	fn cond(resolve: Resolver<'_>) -> Cond;
}

impl sealed::SealedFilter for () {}
impl QueryFilter for () {
	fn cond(_: Resolver<'_>) -> Cond {
		Cond::Always
	}
}

macro_rules! unary_filter {
	($(#[$m:meta])* $name:ident, $variant:ident, $missing:expr, $row:expr) => {
		$(#[$m])*
		pub struct $name<T>(PhantomData<fn() -> T>);
		impl<T: Component> sealed::SealedFilter for $name<T> {}
		impl<T: Component> QueryFilter for $name<T> {
			const ROW_LEVEL: bool = $row;
			fn cond(resolve: Resolver<'_>) -> Cond {
				resolve(TypeInfo::of::<T>()).map_or($missing, Cond::$variant)
			}
		}
	};
}

unary_filter!(
	/// The entity has `T` (without fetching it).
	With,
	With,
	Cond::Never,
	false
);
unary_filter!(
	/// The entity does not have `T`.
	Without,
	Without,
	Cond::Always,
	false
);
unary_filter!(
	/// `T` was added since the reader last cycled its changes.
	Added,
	Added,
	Cond::Never,
	true
);
unary_filter!(
	/// `T` was added or explicitly marked mutated since the reader last cycled its changes.
	Mutated,
	Mutated,
	Cond::Never,
	true
);
unary_filter!(
	/// `T` was removed from this (still living) entity since the reader last cycled its changes.
	Removed,
	Removed,
	Cond::Never,
	true
);

/// True when any one of the filters holds.
pub struct Or<T>(PhantomData<fn() -> T>);

macro_rules! tuple_filter {
	($($F:ident),+) => {
		impl<$($F: QueryFilter),+> sealed::SealedFilter for ($($F,)+) {}
		impl<$($F: QueryFilter),+> QueryFilter for ($($F,)+) {
			const ROW_LEVEL: bool = false $(|| $F::ROW_LEVEL)+;
			fn cond(resolve: Resolver<'_>) -> Cond {
				Cond::And(vec![$($F::cond(&mut *resolve)),+])
			}
		}
		impl<$($F: QueryFilter),+> sealed::SealedFilter for Or<($($F,)+)> {}
		impl<$($F: QueryFilter),+> QueryFilter for Or<($($F,)+)> {
			const ROW_LEVEL: bool = false $(|| $F::ROW_LEVEL)+;
			fn cond(resolve: Resolver<'_>) -> Cond {
				Cond::Or(vec![$($F::cond(&mut *resolve)),+])
			}
		}
	};
}

tuple_filter!(A, B);
tuple_filter!(A, B, C);
tuple_filter!(A, B, C, D);

impl Cond {
	/// Can any row of this archetype match?
	fn possible(&self, a: &Archetype) -> bool {
		match self {
			Cond::Always => true,
			Cond::Never => false,
			Cond::With(c) | Cond::Added(c) | Cond::Mutated(c) => a.has(*c),
			Cond::Without(c) | Cond::Removed(c) => !a.has(*c),
			Cond::And(v) => v.iter().all(|x| x.possible(a)),
			Cond::Or(v) => v.iter().any(|x| x.possible(a)),
		}
	}

	/// Does the answer depend on the row (change masks)?
	fn row_level(&self) -> bool {
		match self {
			Cond::Added(_) | Cond::Mutated(_) | Cond::Removed(_) => true,
			Cond::And(v) | Cond::Or(v) => v.iter().any(Cond::row_level),
			_ => false,
		}
	}

	/// The rows of one 64-row block that match, as a bit mask.
	fn block(&self, cx: &BlockCx<'_>, block: usize) -> u64 {
		match self {
			Cond::Always | Cond::With(_) | Cond::Without(_) => !0,
			Cond::Never => 0,
			Cond::Added(c) => {
				cx.arch
					.added_word(cx.index, cx.page, cx.arch.col(*c).unwrap_or(0), block)
			}
			Cond::Mutated(c) => {
				cx.arch
					.mutated_word(cx.index, cx.page, cx.arch.col(*c).unwrap_or(0), block)
			}
			Cond::Removed(c) => cx.removed_block(*c, block),
			Cond::And(v) => v.iter().fold(!0, |m, x| m & x.block(cx, block)),
			Cond::Or(v) => v
				.iter()
				.filter(|x| x.possible(cx.arch))
				.fold(0, |m, x| m | x.block(cx, block)),
		}
	}

	fn collect(&self, with: &mut Vec<ComponentId>, without: &mut Vec<ComponentId>) {
		match self {
			Cond::With(c) | Cond::Added(c) | Cond::Mutated(c) => with.push(*c),
			Cond::Without(c) => without.push(*c),
			Cond::And(v) => v.iter().for_each(|x| x.collect(with, without)),
			_ => {}
		}
	}
}

struct BlockCx<'a> {
	store: &'a Store,
	arch: &'a Archetype,
	page: usize,
	index: usize,
}

impl BlockCx<'_> {
	fn removed_block(&self, c: ComponentId, block: usize) -> u64 {
		let page_len = self.arch.pages[self.page].len as usize;
		let first = block * 64;
		let last = (first + 64).min(page_len);
		let ents = self.arch.entities_ptr(self.page);
		let mut bits = 0;
		for row in first..last {
			// Safety: rows below the page length hold initialised entity ids.
			let e = unsafe { *ents.add(row) };
			if self.store.removed_generation(self.index, c, e.index()) == e.generation() {
				bits |= 1 << (row - first);
			}
		}
		bits
	}
}

// ---------------------------------------------------------------------------------------------------
// Compiled queries

#[derive(Clone, Copy)]
struct Elem {
	need: NeedKind,
	comp: Option<ComponentId>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum NeedKind {
	Entity,
	Read,
	Write,
	OptRead,
	OptWrite,
	Has,
}

impl NeedKind {
	fn required(self) -> bool {
		matches!(self, NeedKind::Read | NeedKind::Write)
	}
	fn access(self) -> Option<bool> {
		match self {
			NeedKind::Read | NeedKind::OptRead => Some(false),
			NeedKind::Write | NeedKind::OptWrite => Some(true),
			_ => None,
		}
	}
}

#[derive(Clone, Copy)]
struct Match {
	arch: u32,
	cols: [u32; MAX_ELEMS],
	row_level: bool,
}

/// What a query reads and writes, for the scheduler's conflict test.
#[derive(Default, Clone, Debug)]
pub struct QueryAccess {
	pub reads: Vec<ComponentId>,
	pub writes: Vec<ComponentId>,
	pub with: Vec<ComponentId>,
	pub without: Vec<ComponentId>,
}

/// A query compiled against a store: resolved ids and the archetypes that match.
pub struct QueryState<Q: QueryData, F: QueryFilter = ()> {
	elems: Vec<Elem>,
	cond: Cond,
	matches: Vec<Match>,
	scanned: usize,
	registry_len: usize,
	_p: PhantomData<fn() -> (Q, F)>,
}

fn resolve_needs(needs: &[Need], resolve: Resolver<'_>) -> Vec<Elem> {
	needs
		.iter()
		.map(|n| {
			let (need, info) = match *n {
				Need::Entity => (NeedKind::Entity, None),
				Need::Read(i) => (NeedKind::Read, Some(i)),
				Need::Write(i) => (NeedKind::Write, Some(i)),
				Need::OptRead(i) => (NeedKind::OptRead, Some(i)),
				Need::OptWrite(i) => (NeedKind::OptWrite, Some(i)),
				Need::Has(i) => (NeedKind::Has, Some(i)),
			};
			Elem {
				need,
				comp: info.and_then(&mut *resolve),
			}
		})
		.collect()
}

impl<Q: QueryData, F: QueryFilter> QueryState<Q, F> {
	/// Compiles without registering types: a type no entity has yet simply matches nothing.
	pub fn new(registry: &Registry) -> Self {
		Self::build(registry.len(), &mut |ti| registry.get_by_type(ti.type_id))
	}

	/// Compiles and registers the types, so the access is known before any entity has them.
	pub fn new_registering(registry: &mut Registry) -> Self {
		let len = registry.len();
		let s = Self::build(len, &mut |ti| Some(registry.register_info(ti)));
		Self {
			registry_len: registry.len(),
			..s
		}
	}

	fn build(registry_len: usize, resolve: Resolver<'_>) -> Self {
		let needs = Q::needs();
		assert!(needs.len() <= MAX_ELEMS);
		let elems = resolve_needs(&needs, &mut *resolve);
		let cond = F::cond(resolve);
		let s = Self {
			elems,
			cond,
			matches: Vec::new(),
			scanned: 0,
			registry_len,
			_p: PhantomData,
		};
		s.assert_no_self_conflict();
		s
	}

	fn assert_no_self_conflict(&self) {
		for (i, a) in self.elems.iter().enumerate() {
			for b in &self.elems[i + 1..] {
				let same = a.comp.is_some() && a.comp == b.comp;
				let touches = a.need.access().is_some() && b.need.access().is_some();
				let writes = a.need.access() == Some(true) || b.need.access() == Some(true);
				assert!(
					!(same && touches && writes),
					"a query asks for the same component twice with a write"
				);
			}
		}
	}

	/// What the query reads and writes, and the components it requires or excludes.
	pub fn access(&self) -> QueryAccess {
		let mut acc = QueryAccess::default();
		for e in &self.elems {
			let Some(c) = e.comp else { continue };
			match e.need.access() {
				Some(false) => acc.reads.push(c),
				Some(true) => acc.writes.push(c),
				None => {}
			}
			if e.need.required() {
				acc.with.push(c);
			}
		}
		self.cond.collect(&mut acc.with, &mut acc.without);
		acc
	}

	fn refresh(&mut self, store: &Store) {
		if store.registry().len() != self.registry_len {
			// Types registered since: elements that were unresolved may match now.
			let reg = store.registry();
			let s = Self::build(reg.len(), &mut |ti| reg.get_by_type(ti.type_id));
			self.elems = s.elems;
			self.cond = s.cond;
			self.matches.clear();
			self.scanned = 0;
			self.registry_len = reg.len();
		}
		let archetypes = store.archetypes();
		for a in &archetypes[self.scanned..] {
			if let Some(m) = self.match_archetype(a) {
				self.matches.push(m);
			}
		}
		self.scanned = archetypes.len();
	}

	fn match_archetype(&self, a: &Archetype) -> Option<Match> {
		if !self.cond.possible(a) {
			return None;
		}
		let mut cols = [ABSENT; MAX_ELEMS];
		for (i, e) in self.elems.iter().enumerate() {
			let col = e.comp.and_then(|c| a.col(c));
			if e.need.required() && col.is_none() {
				return None;
			}
			if let Some(col) = col {
				cols[i] = col as u32;
			}
		}
		Some(Match {
			arch: a.id,
			cols,
			row_level: self.cond.row_level(),
		})
	}

	/// Borrows the columns the query needs and returns the iterable borrow. Panics on a conflict with a
	/// borrow that is alive (the scheduler's plan keeps that from happening).
	pub fn borrow<'w>(&'w mut self, store: &'w Store) -> QueryBorrow<'w, Q, F> {
		self.try_borrow(store, 0).unwrap_or_else(|e| panic!("{e}"))
	}

	/// As `borrow`, reading change masks of reader `index`, and returning the conflict instead of panicking.
	pub fn try_borrow<'w>(
		&'w mut self,
		store: &'w Store,
		index: usize,
	) -> Result<QueryBorrow<'w, Q, F>, BorrowError> {
		self.refresh(store);
		QueryBorrow::acquire(StateHolder::Borrowed(self), store, index, false)
	}

	/// Exclusive access through `&mut Store`: no flags needed.
	pub fn borrow_mut<'w>(&'w mut self, store: &'w mut Store) -> QueryBorrow<'w, Q, F> {
		self.refresh(store);
		let store: &'w Store = store;
		QueryBorrow::acquire(StateHolder::Borrowed(self), store, 0, true)
			.expect("exclusive borrow cannot conflict")
	}
}

/// A column that is already borrowed in a conflicting way.
#[derive(Debug, Clone)]
pub struct BorrowError {
	pub component: &'static str,
	pub write: bool,
}

impl std::fmt::Display for BorrowError {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		write!(
			f,
			"access conflict: {} of component {} while it is borrowed",
			if self.write { "write" } else { "read" },
			self.component
		)
	}
}

impl std::error::Error for BorrowError {}

enum StateHolder<'w, Q: QueryData, F: QueryFilter> {
	Owned(QueryState<Q, F>),
	Borrowed(&'w mut QueryState<Q, F>),
}

impl<Q: QueryData, F: QueryFilter> std::ops::Deref for StateHolder<'_, Q, F> {
	type Target = QueryState<Q, F>;
	fn deref(&self) -> &Self::Target {
		match self {
			StateHolder::Owned(s) => s,
			StateHolder::Borrowed(s) => s,
		}
	}
}

/// A query in use: holds the column flags until dropped.
pub struct QueryBorrow<'w, Q: QueryData, F: QueryFilter = ()> {
	state: StateHolder<'w, Q, F>,
	store: &'w Store,
	index: usize,
	exclusive: bool,
	locked_through: usize,
}

impl<'w, Q: QueryData, F: QueryFilter> QueryBorrow<'w, Q, F> {
	pub(super) fn owned(
		store: &'w Store,
		index: usize,
		exclusive: bool,
	) -> Result<Self, BorrowError> {
		let mut state = QueryState::<Q, F>::new(store.registry());
		state.refresh(store);
		Self::acquire(StateHolder::Owned(state), store, index, exclusive)
	}

	fn acquire(
		state: StateHolder<'w, Q, F>,
		store: &'w Store,
		index: usize,
		exclusive: bool,
	) -> Result<Self, BorrowError> {
		let mut this = Self {
			state,
			store,
			index,
			exclusive,
			locked_through: 0,
		};
		if exclusive {
			return Ok(this);
		}
		for i in 0..this.state.matches.len() {
			this.lock_match(i)?;
			this.locked_through = i + 1;
		}
		Ok(this)
	}

	fn lock_match(&self, i: usize) -> Result<(), BorrowError> {
		let m = &self.state.matches[i];
		let arch = &self.store.archetypes()[m.arch as usize];
		for (k, e) in self.state.elems.iter().enumerate() {
			let Some(write) = e.need.access() else {
				continue;
			};
			if m.cols[k] == ABSENT {
				continue;
			}
			let flag = &arch.borrows[m.cols[k] as usize];
			let ok = if write {
				flag.compare_exchange(0, -1, Ordering::Acquire, Ordering::Relaxed)
					.is_ok()
			} else {
				super::try_read_lock(flag)
			};
			if !ok {
				// Undo the columns of this match taken before the failure.
				self.unlock_match_upto(i, k);
				let info = self.store.registry().info(arch.comps[m.cols[k] as usize]);
				return Err(BorrowError {
					component: info.name,
					write,
				});
			}
		}
		Ok(())
	}

	fn unlock_match_upto(&self, i: usize, upto_elem: usize) {
		let m = &self.state.matches[i];
		let arch = &self.store.archetypes()[m.arch as usize];
		for (k, e) in self.state.elems.iter().enumerate().take(upto_elem) {
			let Some(write) = e.need.access() else {
				continue;
			};
			if m.cols[k] == ABSENT {
				continue;
			}
			let flag = &arch.borrows[m.cols[k] as usize];
			if write {
				flag.store(0, Ordering::Release);
			} else {
				flag.fetch_sub(1, Ordering::Release);
			}
		}
	}

	fn source(&self) -> Src<'_> {
		Src {
			matches: &self.state.matches,
			elems: &self.state.elems,
			cond: &self.state.cond,
			store: self.store,
			index: self.index,
		}
	}

	/// Every chunk: one per page of every matching archetype.
	pub fn chunks(&mut self) -> Batches<'_, Q> {
		self.batches(usize::MAX)
	}

	/// Chunks of at most `rows` rows (rounded up to a multiple of 64), disjoint, for parallel work.
	pub fn batches(&mut self, rows: usize) -> Batches<'_, Q> {
		let rows = rows.div_ceil(64).saturating_mul(64).max(64);
		Batches {
			src: self.source(),
			cur: Cursor {
				m: 0,
				page: 0,
				start: 0,
			},
			rows,
			_p: PhantomData,
		}
	}

	/// All matching items, archetype by archetype, page by page, row by row.
	pub fn iter(&mut self) -> Iter<'_, Q, F> {
		Iter::new(self.source())
	}

	/// Calls `f` for every matching item.
	pub fn for_each(&mut self, mut f: impl FnMut(Q::Item<'_>)) {
		for chunk in self.chunks() {
			chunk.for_each(&mut f);
		}
	}

	/// Number of matching entities.
	pub fn count(&mut self) -> usize {
		self.iter().count()
	}
}

/// The parts of a borrow that chunk generation needs, without the filter type.
#[derive(Clone, Copy)]
struct Src<'a> {
	matches: &'a [Match],
	elems: &'a [Elem],
	cond: &'a Cond,
	store: &'a Store,
	index: usize,
}

impl<'a> Src<'a> {
	fn page_ptrs(&self, arch: &Archetype, m: &Match, page: usize) -> [RawPtr; MAX_ELEMS] {
		let mut ptrs = [RawPtr(std::ptr::null_mut()); MAX_ELEMS];
		for (k, e) in self.elems.iter().enumerate() {
			ptrs[k] = RawPtr(match e.need {
				NeedKind::Entity => arch.entities_ptr(page).cast(),
				_ if m.cols[k] == ABSENT => std::ptr::null_mut(),
				_ => arch.col_ptr(page, m.cols[k] as usize),
			});
		}
		ptrs
	}
}

/// Where chunk generation stands: copied in and out by value, so no pointer into an iterator escapes.
#[derive(Clone, Copy)]
struct Cursor {
	m: usize,
	page: usize,
	start: usize,
}

/// The next chunk after `cur`, and the cursor behind it.
#[inline(never)]
fn advance<'a, Q: QueryData>(
	src: Src<'a>,
	mut cur: Cursor,
	rows: usize,
) -> Option<(Chunk<'a, Q>, Cursor)> {
	loop {
		let m = src.matches.get(cur.m)?;
		let arch = &src.store.archetypes()[m.arch as usize];
		if cur.page >= arch.pages.len() {
			cur = Cursor {
				m: cur.m + 1,
				page: 0,
				start: 0,
			};
			continue;
		}
		let len = arch.pages[cur.page].len as usize;
		if cur.start >= len {
			cur = Cursor {
				m: cur.m,
				page: cur.page + 1,
				start: 0,
			};
			continue;
		}
		let (page, start) = (cur.page, cur.start);
		let end = start.saturating_add(rows).min(len);
		let chunk = Chunk {
			ptrs: src.page_ptrs(arch, m, page),
			start,
			end,
			filter: m.row_level.then_some(RowFilter {
				cond: src.cond,
				store: src.store,
				arch,
				page,
				index: src.index,
			}),
			_p: PhantomData,
		};
		return Some((
			chunk,
			Cursor {
				m: cur.m,
				page,
				start: end,
			},
		));
	}
}

/// The chunks of a query, made one at a time.
pub struct Batches<'a, Q: QueryData> {
	src: Src<'a>,
	cur: Cursor,
	rows: usize,
	_p: PhantomData<fn() -> Q>,
}

impl<'a, Q: QueryData> Iterator for Batches<'a, Q> {
	type Item = Chunk<'a, Q>;

	fn next(&mut self) -> Option<Chunk<'a, Q>> {
		let (chunk, cur) = advance::<Q>(self.src, self.cur, self.rows)?;
		self.cur = cur;
		Some(chunk)
	}
}

impl<Q: QueryData, F: QueryFilter> Drop for QueryBorrow<'_, Q, F> {
	fn drop(&mut self) {
		if self.exclusive {
			return;
		}
		for i in 0..self.locked_through {
			self.unlock_match_upto(i, usize::MAX);
		}
	}
}

#[derive(Clone, Copy)]
struct RowFilter<'a> {
	cond: &'a Cond,
	store: &'a Store,
	arch: &'a Archetype,
	page: usize,
	index: usize,
}

/// A row range of one page of one archetype: the unit of iteration and of parallel work.
pub struct Chunk<'a, Q: QueryData> {
	ptrs: [RawPtr; MAX_ELEMS],
	start: usize,
	end: usize,
	filter: Option<RowFilter<'a>>,
	_p: PhantomData<fn() -> Q>,
}

impl<'a, Q: QueryData> Chunk<'a, Q> {
	/// Rows in the range (before any change filter).
	pub fn len(&self) -> usize {
		self.end - self.start
	}

	pub fn is_empty(&self) -> bool {
		self.start == self.end
	}

	/// Calls `f` for every matching row.
	pub fn for_each(self, mut f: impl FnMut(Q::Item<'a>)) {
		match &self.filter {
			None => {
				for row in self.start..self.end {
					// Safety: rows are live and unique to this chunk; the query borrow holds the flags.
					f(unsafe { Q::items(&self.ptrs, row) });
				}
			}
			Some(filter) => {
				let cx = BlockCx {
					store: filter.store,
					arch: filter.arch,
					page: filter.page,
					index: filter.index,
				};
				for block in self.start / 64..self.end.div_ceil(64) {
					let mut bits = filter.cond.block(&cx, block);
					while bits != 0 {
						let row = block * 64 + bits.trailing_zeros() as usize;
						bits &= bits - 1;
						if row >= self.start && row < self.end {
							// Safety: as above.
							f(unsafe { Q::items(&self.ptrs, row) });
						}
					}
				}
			}
		}
	}
}

impl<'a, Q: QueryData> IntoIterator for Chunk<'a, Q> {
	type Item = Q::Item<'a>;
	type IntoIter = ChunkIter<'a, Q>;
	fn into_iter(self) -> ChunkIter<'a, Q> {
		let (block, bits) = match &self.filter {
			Some(f) if self.start < self.end => {
				let b = self.start / 64;
				let cx = BlockCx {
					store: f.store,
					arch: f.arch,
					page: f.page,
					index: f.index,
				};
				(b, f.cond.block(&cx, b))
			}
			_ => (0, 0),
		};
		ChunkIter {
			row: self.start,
			chunk: self,
			block,
			bits,
		}
	}
}

/// Iterator over the rows of one chunk.
pub struct ChunkIter<'a, Q: QueryData> {
	chunk: Chunk<'a, Q>,
	row: usize,
	block: usize,
	bits: u64,
}

impl<'a, Q: QueryData> Iterator for ChunkIter<'a, Q> {
	type Item = Q::Item<'a>;

	#[inline]
	fn next(&mut self) -> Option<Self::Item> {
		let Some(filter) = &self.chunk.filter else {
			if self.row >= self.chunk.end {
				return None;
			}
			let row = self.row;
			self.row += 1;
			// Safety: as in `Chunk::for_each`.
			return Some(unsafe { Q::items(&self.chunk.ptrs, row) });
		};
		loop {
			if self.bits != 0 {
				let row = self.block * 64 + self.bits.trailing_zeros() as usize;
				self.bits &= self.bits - 1;
				if row >= self.chunk.start && row < self.chunk.end {
					// Safety: as in `Chunk::for_each`.
					return Some(unsafe { Q::items(&self.chunk.ptrs, row) });
				}
				continue;
			}
			self.block += 1;
			if self.block * 64 >= self.chunk.end {
				return None;
			}
			let cx = BlockCx {
				store: filter.store,
				arch: filter.arch,
				page: filter.page,
				index: filter.index,
			};
			self.bits = filter.cond.block(&cx, self.block);
		}
	}
}

/// Iterator over all matching items of a query.
///
/// Dense chunks run on fields of the iterator itself, and only the `batches` field has its address taken
/// by a call: an `&mut self` helper would pin `row`, `end` and the column pointers in memory and reload
/// them after every write the kernel makes (measured: 3.8 us against 2.5 us for hecs on the light kernel).
/// A query with a change filter (`F::ROW_LEVEL`) goes through `ChunkIter` instead.
pub struct Iter<'a, Q: QueryData, F: QueryFilter = ()> {
	src: Src<'a>,
	cur: Cursor,
	ptrs: [RawPtr; MAX_ELEMS],
	row: usize,
	end: usize,
	masked: Option<ChunkIter<'a, Q>>,
	_f: PhantomData<fn() -> F>,
}

impl<'a, Q: QueryData, F: QueryFilter> Iter<'a, Q, F> {
	fn new(src: Src<'a>) -> Self {
		Self {
			src,
			cur: Cursor {
				m: 0,
				page: 0,
				start: 0,
			},
			ptrs: [RawPtr(std::ptr::null_mut()); MAX_ELEMS],
			row: 0,
			end: 0,
			masked: None,
			_f: PhantomData,
		}
	}

	#[inline(never)]
	fn next_masked(&mut self) -> Option<Q::Item<'a>> {
		loop {
			if let Some(it) = &mut self.masked {
				if let Some(item) = it.next() {
					return Some(item);
				}
			}
			let (chunk, cur) = advance::<Q>(self.src, self.cur, usize::MAX)?;
			self.cur = cur;
			self.masked = Some(chunk.into_iter());
		}
	}
}

impl<'a, Q: QueryData, F: QueryFilter> Iterator for Iter<'a, Q, F> {
	type Item = Q::Item<'a>;

	#[inline]
	fn next(&mut self) -> Option<Self::Item> {
		if F::ROW_LEVEL {
			return self.next_masked();
		}
		loop {
			if self.row < self.end {
				let r = self.row;
				self.row += 1;
				// Safety: as in `Chunk::for_each`.
				return Some(unsafe { Q::items(&self.ptrs, r) });
			}
			let (chunk, cur) = advance::<Q>(self.src, self.cur, usize::MAX)?;
			self.cur = cur;
			self.ptrs = chunk.ptrs;
			self.row = chunk.start;
			self.end = chunk.end;
		}
	}
}
