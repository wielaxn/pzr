//! Rust port of eldritch engine (C++) by its author, Apache-2.0. Throwaway spike, not the core.
//!
//! Archetypes (one per set of component types) and their pages: one allocation per page holding the
//! entity ids and one column per component, plus the per-row `added` and `mutated` bit masks that feed the
//! change filters.

use std::alloc::{self, Layout};
use std::sync::atomic::AtomicIsize;

use super::entity::Entity;
use super::registry::{ComponentId, Registry};

/// Number of independent readers of the change masks (el: fixed tick and render frame).
pub const REACTIVITY_INDEXES: usize = 2;

const TARGET_PAGE_BYTES: usize = 64 * 1024;
const MIN_PAGE_ROWS: usize = 64;
const MAX_PAGE_ROWS: usize = 4096;

/// One block of rows of an archetype.
pub(crate) struct Page {
	base: *mut u8,
	/// Rows in use.
	pub len: u32,
	/// `[index][column * words + word]` bit per row.
	added: [Vec<u64>; REACTIVITY_INDEXES],
	mutated: [Vec<u64>; REACTIVITY_INDEXES],
}

// Safety: a page owns its allocation, which holds only `Component` values (`Send + Sync`). Shared access
// to the cells is arbitrated by the column flags of the archetype and exclusive access needs `&mut Store`.
unsafe impl Send for Page {}
unsafe impl Sync for Page {}

/// All entities that have exactly one set of component types.
pub(crate) struct Archetype {
	pub id: u32,
	/// Sorted component ids; the column order.
	pub comps: Box<[ComponentId]>,
	pub sizes: Box<[usize]>,
	drops: Box<[Option<unsafe fn(*mut u8)>]>,
	offsets: Box<[usize]>,
	/// Bit per component id.
	pub fingerprint: Box<[u64]>,
	pub shift: u32,
	row_mask: u32,
	words: usize,
	page_layout: Layout,
	pub pages: Vec<Page>,
	pub len: u32,
	/// Runtime borrow flag per column: n > 0 readers, -1 one writer.
	pub borrows: Box<[AtomicIsize]>,
	pub add_edges: super::registry::FastMap<u32, usize>,
	pub remove_edges: super::registry::FastMap<u32, usize>,
}

fn align_up(x: usize, a: usize) -> usize {
	(x + a - 1) & !(a - 1)
}

impl Archetype {
	pub fn new(id: u32, comps: Vec<ComponentId>, registry: &Registry) -> Self {
		let infos: Vec<_> = comps.iter().map(|&c| *registry.info(c)).collect();
		let sizes: Vec<usize> = infos.iter().map(|i| i.layout.size()).collect();
		let row_bytes = std::mem::size_of::<Entity>() + sizes.iter().sum::<usize>();
		let fit = (TARGET_PAGE_BYTES / row_bytes).max(1);
		let rows = (1usize << fit.ilog2()).clamp(MIN_PAGE_ROWS, MAX_PAGE_ROWS);
		let mut cursor = rows * std::mem::size_of::<Entity>();
		let mut align = 16usize;
		let mut offsets = Vec::with_capacity(comps.len());
		for info in &infos {
			cursor = align_up(cursor, info.layout.align());
			offsets.push(cursor);
			cursor += rows * info.layout.size();
			align = align.max(info.layout.align());
		}
		let page_layout = Layout::from_size_align(cursor.max(1), align).expect("page layout");
		let max_id = comps
			.iter()
			.map(|c| c.0 as usize)
			.max()
			.map_or(0, |m| m + 1);
		let mut fingerprint = vec![0u64; max_id.div_ceil(64)];
		for c in &comps {
			fingerprint[c.0 as usize / 64] |= 1 << (c.0 % 64);
		}
		Self {
			id,
			borrows: comps.iter().map(|_| AtomicIsize::new(0)).collect(),
			drops: infos.iter().map(|i| i.drop).collect(),
			comps: comps.into_boxed_slice(),
			sizes: sizes.into_boxed_slice(),
			offsets: offsets.into_boxed_slice(),
			fingerprint: fingerprint.into_boxed_slice(),
			shift: rows.trailing_zeros(),
			row_mask: rows as u32 - 1,
			words: rows / 64,
			page_layout,
			pages: Vec::new(),
			len: 0,
			add_edges: Default::default(),
			remove_edges: Default::default(),
		}
	}

	pub fn has(&self, c: ComponentId) -> bool {
		self.fingerprint
			.get(c.0 as usize / 64)
			.is_some_and(|w| w >> (c.0 % 64) & 1 == 1)
	}

	/// Column index of a component, if this archetype has it.
	pub fn col(&self, c: ComponentId) -> Option<usize> {
		self.comps.binary_search(&c).ok()
	}

	fn page_of(&self, row: u32) -> (usize, usize) {
		((row >> self.shift) as usize, (row & self.row_mask) as usize)
	}

	pub fn entities_ptr(&self, page: usize) -> *mut Entity {
		self.pages[page].base.cast()
	}

	pub fn col_ptr(&self, page: usize, col: usize) -> *mut u8 {
		// Safety: offsets lie inside the page allocation by construction of `page_layout`.
		unsafe { self.pages[page].base.add(self.offsets[col]) }
	}

	/// Pointer to one cell. `row` is the archetype-wide row.
	pub fn cell(&self, col: usize, row: u32) -> *mut u8 {
		let (page, within) = self.page_of(row);
		// Safety: `within` < rows per page, so the cell is inside the column.
		unsafe { self.col_ptr(page, col).add(within * self.sizes[col]) }
	}

	pub fn set_entity(&mut self, row: u32, entity: Entity) {
		let (page, within) = self.page_of(row);
		// Safety: `within` < rows per page, so the slot is inside the entity array of the page.
		unsafe { self.entities_ptr(page).add(within).write(entity) };
	}

	pub fn entity_at(&self, row: u32) -> Entity {
		let (page, within) = self.page_of(row);
		// Safety: rows below `len` hold initialised entity ids.
		unsafe { *self.entities_ptr(page).add(within) }
	}

	fn alloc_page(&self) -> Page {
		// Safety: the layout has non-zero size and a power-of-two alignment.
		let base = unsafe { alloc::alloc(self.page_layout) };
		if base.is_null() {
			alloc::handle_alloc_error(self.page_layout);
		}
		let words = self.comps.len() * self.words;
		Page {
			base,
			len: 0,
			added: std::array::from_fn(|_| vec![0; words]),
			mutated: std::array::from_fn(|_| vec![0; words]),
		}
	}

	/// Appends a row for `entity`; the caller fills the cells and sets the change bits.
	pub fn push_row(&mut self, entity: Entity) -> u32 {
		let row = self.len;
		let (page, within) = self.page_of(row);
		if page == self.pages.len() {
			let fresh = self.alloc_page();
			self.pages.push(fresh);
		}
		self.pages[page].len += 1;
		// Safety: `within` < rows per page; the slot is inside the entity array of the page.
		unsafe { self.entities_ptr(page).add(within).write(entity) };
		self.len += 1;
		row
	}

	/// Removes the last row (its cells were moved or dropped already) and frees an emptied page.
	pub fn pop_last_row(&mut self) {
		let (page, _) = self.page_of(self.len - 1);
		self.len -= 1;
		self.pages[page].len -= 1;
		if self.pages[page].len == 0 {
			let dead = self.pages.pop().expect("last page");
			// Safety: allocated with `page_layout`, and holds no live cells.
			unsafe { alloc::dealloc(dead.base, self.page_layout) };
		}
	}

	/// Drops every cell of one row in place.
	pub fn drop_row(&mut self, row: u32) {
		for col in 0..self.comps.len() {
			if let Some(drop) = self.drops[col] {
				// Safety: the row is live, the cell holds an initialised value of the column's type.
				unsafe { drop(self.cell(col, row)) };
			}
		}
	}

	// --- change masks ---

	fn bit(&self, col: usize, row: u32) -> (usize, usize, u64) {
		let (page, within) = self.page_of(row);
		(page, col * self.words + within / 64, 1u64 << (within % 64))
	}

	/// Marks a freshly written cell as added and mutated for every reader.
	pub fn mark_added(&mut self, col: usize, row: u32) {
		let (page, word, bit) = self.bit(col, row);
		let p = &mut self.pages[page];
		for r in 0..REACTIVITY_INDEXES {
			p.added[r][word] |= bit;
			p.mutated[r][word] |= bit;
		}
	}

	/// Marks every cell of a new row (a spawn).
	pub fn mark_row_added(&mut self, row: u32) {
		let (page, within) = self.page_of(row);
		let (w, bit) = (within / 64, 1u64 << (within % 64));
		let words = self.words;
		let p = &mut self.pages[page];
		for r in 0..REACTIVITY_INDEXES {
			for col in 0..self.comps.len() {
				p.added[r][col * words + w] |= bit;
				p.mutated[r][col * words + w] |= bit;
			}
		}
	}

	pub fn mark_mutated(&mut self, col: usize, row: u32) {
		let (page, word, bit) = self.bit(col, row);
		let p = &mut self.pages[page];
		for r in 0..REACTIVITY_INDEXES {
			p.mutated[r][word] |= bit;
		}
	}

	fn get_bits(
		&self,
		col: usize,
		row: u32,
	) -> ([bool; REACTIVITY_INDEXES], [bool; REACTIVITY_INDEXES]) {
		let (page, word, bit) = self.bit(col, row);
		let p = &self.pages[page];
		(
			std::array::from_fn(|r| p.added[r][word] & bit != 0),
			std::array::from_fn(|r| p.mutated[r][word] & bit != 0),
		)
	}

	fn set_bits(
		&mut self,
		col: usize,
		row: u32,
		bits: ([bool; REACTIVITY_INDEXES], [bool; REACTIVITY_INDEXES]),
	) {
		let (page, word, bit) = self.bit(col, row);
		let p = &mut self.pages[page];
		for r in 0..REACTIVITY_INDEXES {
			if bits.0[r] {
				p.added[r][word] |= bit;
			} else {
				p.added[r][word] &= !bit;
			}
			if bits.1[r] {
				p.mutated[r][word] |= bit;
			} else {
				p.mutated[r][word] &= !bit;
			}
		}
	}

	pub fn clear_row_bits(&mut self, row: u32) {
		for col in 0..self.comps.len() {
			self.set_bits(
				col,
				row,
				([false; REACTIVITY_INDEXES], [false; REACTIVITY_INDEXES]),
			);
		}
	}

	/// Copies the bits of every column from `from` to `to` inside this archetype.
	pub fn copy_row_bits(&mut self, from: u32, to: u32) {
		for col in 0..self.comps.len() {
			let bits = self.get_bits(col, from);
			self.set_bits(col, to, bits);
		}
	}

	/// Copies the bits of one column of `src` row to one column of `self` row.
	pub fn copy_bits_from(
		&mut self,
		col: usize,
		row: u32,
		src: &Archetype,
		src_col: usize,
		src_row: u32,
	) {
		let bits = src.get_bits(src_col, src_row);
		self.set_bits(col, row, bits);
	}

	/// 64 rows of the added mask of one column in one page.
	pub fn added_word(&self, index: usize, page: usize, col: usize, block: usize) -> u64 {
		self.pages[page].added[index][col * self.words + block]
	}

	pub fn mutated_word(&self, index: usize, page: usize, col: usize, block: usize) -> u64 {
		self.pages[page].mutated[index][col * self.words + block]
	}

	/// Forgets the changes seen by one reader.
	pub fn clear_reactivity(&mut self, index: usize) {
		for p in &mut self.pages {
			p.added[index].fill(0);
			p.mutated[index].fill(0);
		}
	}
}

impl Drop for Archetype {
	fn drop(&mut self) {
		for row in 0..self.len {
			self.drop_row(row);
		}
		for page in self.pages.drain(..) {
			// Safety: allocated with `page_layout`; every live cell was dropped above.
			unsafe { alloc::dealloc(page.base, self.page_layout) };
		}
	}
}
