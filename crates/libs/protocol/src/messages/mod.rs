//! Packet body codecs, one module per group of related packets. Every message type has the same two methods:
//! `read(&mut Reader)` and `write(&self, &mut Writer)`. Layouts are in `spec/protocol/login-handshake.md`,
//! `spec/protocol/packets-first-set.md` and `spec/protocol/packets-second-set.md`; each type's doc names its rule.

pub mod animals;
pub mod character;
pub mod chat;
pub mod climate;
pub mod checksum;
pub mod chunks;
pub mod combat;
pub mod combat_parts;
pub mod commands;
pub mod downloads;
pub mod iso_region;
pub mod items;
pub mod map_objects;
pub mod login;
pub mod notices;
pub mod player;
pub mod radio;
pub mod vehicles;
pub mod vitals;
pub mod weather;
pub mod world;
pub mod zombies;
