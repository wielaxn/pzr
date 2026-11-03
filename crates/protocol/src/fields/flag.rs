//! The boolean byte.

/// A boolean sent as a whole byte. The raw byte is kept so that a message re-encodes exactly even if a sender used a
/// nonzero value other than 1 (spec E2.6).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Flag(pub u8);

impl Flag {
    /// The canonical byte for a boolean: 1 or 0.
    pub const fn new(on: bool) -> Self {
        Self(on as u8)
    }

    /// True for any nonzero byte.
    pub const fn is_set(self) -> bool {
        self.0 != 0
    }
}

impl From<bool> for Flag {
    fn from(on: bool) -> Self {
        Self::new(on)
    }
}
