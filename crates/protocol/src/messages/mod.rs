//! Packet body codecs, one module per group of related packets. Every message type has the same two methods:
//! `read(&mut Reader)` and `write(&self, &mut Writer)`. Layouts are in `spec/protocol/login-handshake.md` and
//! `spec/protocol/packets-first-set.md`; each type's doc names its rule.

pub mod character;
pub mod checksum;
pub mod chunks;
pub mod commands;
pub mod downloads;
pub mod login;
pub mod player;
pub mod vitals;
pub mod world;
