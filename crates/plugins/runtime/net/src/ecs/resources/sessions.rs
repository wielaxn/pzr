//! Which entity is the session of which client.

use std::collections::BTreeMap;
use std::net::SocketAddrV4;

use pz_entities::hecs::Entity;

/// The session entity of each connected client address.
#[derive(Debug, Default)]
pub struct Sessions(pub BTreeMap<SocketAddrV4, Entity>);
