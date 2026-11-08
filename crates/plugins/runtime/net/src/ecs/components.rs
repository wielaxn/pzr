//! The parts of a client's session. A session is an entity with all of them; the systems that handle the client read and write the
//! ones they need.

use std::net::SocketAddrV4;

use crate::logic::schedule::Schedule;
use crate::types::events::{LeftReason, ServerPhase};

/// The address the client's datagrams come from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClientAddress(pub SocketAddrV4);

/// Where the client stands in the login script.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LoginPhase(pub ServerPhase);

/// The user name, once the login was accepted.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PlayerName(pub Option<String>);

/// The slot of the client's player.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PlayerSlot(pub u8);

/// The position of the client's player as its last update reported it (the server accepts it unchecked).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct PlayerPosition(pub Option<(f32, f32, f32)>);

/// The packets the server repeats to this client and when each is next due.
#[derive(Debug)]
pub struct PeriodicSchedule(pub Schedule);

/// Set when the session is to end: a refused client is sent what is queued and then disconnected, a client that went is just removed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Leaving(pub Option<LeftReason>);
