//! Typed ids: a plain index tagged with the kind of thing it names, so an item id cannot be passed where a
//! recipe id is expected.
//!
//! These ids are independent of the entity store. Generational entity handles live in `pz-entities`; the ids here
//! name things that never despawn, such as loaded item definitions or registered tags.

use std::cmp::Ordering;
use std::fmt;
use std::hash::{Hash, Hasher};
use std::marker::PhantomData;

use crate::CoreError;

/// An index into a table of `Kind` things. `Kind` is a marker type and is never stored.
pub struct Id<Kind> {
    index: u32,
    kind: PhantomData<fn() -> Kind>,
}

impl<Kind> Id<Kind> {
    /// The id at position `index` of its table.
    pub const fn new(index: u32) -> Self {
        Id {
            index,
            kind: PhantomData,
        }
    }

    /// The position of this id in its table.
    pub const fn index(self) -> u32 {
        self.index
    }

    /// The position as a `usize`, for indexing a `Vec`.
    pub const fn slot(self) -> usize {
        self.index as usize
    }
}

// Written by hand because derives would require `Kind` itself to be Copy, Eq and so on.
impl<Kind> Clone for Id<Kind> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<Kind> Copy for Id<Kind> {}

impl<Kind> PartialEq for Id<Kind> {
    fn eq(&self, other: &Self) -> bool {
        self.index == other.index
    }
}

impl<Kind> Eq for Id<Kind> {}

impl<Kind> PartialOrd for Id<Kind> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl<Kind> Ord for Id<Kind> {
    fn cmp(&self, other: &Self) -> Ordering {
        self.index.cmp(&other.index)
    }
}

impl<Kind> Hash for Id<Kind> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.index.hash(state);
    }
}

impl<Kind> fmt::Debug for Id<Kind> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let kind = std::any::type_name::<Kind>()
            .rsplit("::")
            .next()
            .unwrap_or("?");
        write!(f, "Id<{kind}>({})", self.index)
    }
}

/// Hands out ids of one kind in increasing order, starting at 0.
pub struct IdSequence<Kind> {
    next: u32,
    kind: PhantomData<fn() -> Kind>,
}

impl<Kind> IdSequence<Kind> {
    /// A sequence whose first id is 0.
    pub const fn new() -> Self {
        IdSequence {
            next: 0,
            kind: PhantomData,
        }
    }

    /// The next unused id.
    pub fn allocate(&mut self) -> Result<Id<Kind>, CoreError> {
        let id = Id::new(self.next);
        self.next = self.next.checked_add(1).ok_or(CoreError::IdsExhausted)?;
        Ok(id)
    }

    /// How many ids have been handed out.
    pub const fn len(&self) -> u32 {
        self.next
    }

    /// True when no id has been handed out yet.
    pub const fn is_empty(&self) -> bool {
        self.next == 0
    }
}

impl<Kind> Default for IdSequence<Kind> {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    struct Apple;

    #[test]
    fn sequence_hands_out_distinct_increasing_ids() {
        let mut ids = IdSequence::<Apple>::new();
        let drawn: Vec<_> = (0..100).map(|_| ids.allocate().unwrap()).collect();
        assert!(drawn.windows(2).all(|w| w[0] < w[1]));
        assert_eq!(drawn.iter().collect::<HashSet<_>>().len(), 100);
        assert_eq!(drawn[0].slot(), 0);
        assert_eq!(ids.len(), 100);
    }

    #[test]
    fn sequence_reports_exhaustion_instead_of_wrapping() {
        let mut ids = IdSequence::<Apple> {
            next: u32::MAX,
            kind: PhantomData,
        };
        assert!(ids.allocate().is_err());
    }
}
