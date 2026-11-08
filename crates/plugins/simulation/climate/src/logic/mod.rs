//! The pure rules of the in-game clock and the calendar: no resources, no scheduler. `clock` is from
//! `pz-sim`; the world-age arithmetic it needs sits in `age`, the part of the old item aging file that the
//! clock shares.

pub mod age;
pub mod clock;
pub mod error;
pub mod start_options;
