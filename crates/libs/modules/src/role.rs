//! The three Lua roles of a module folder (spec/mods/pzr-layout.md PM2.7): the folders `shared`, `client` and `server` of a Lua root.

/// The role a Lua file runs in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Role {
	Shared,
	Client,
	Server,
}

impl Role {
	pub const ALL: [Role; 3] = [Role::Shared, Role::Client, Role::Server];

	/// The folder name below a Lua root.
	pub fn folder(self) -> &'static str {
		match self {
			Role::Shared => "shared",
			Role::Client => "client",
			Role::Server => "server",
		}
	}

	pub fn from_folder(name: &str) -> Option<Role> {
		Role::ALL.into_iter().find(|role| role.folder() == name)
	}
}

/// Which program runs the Lua, and so which passes run in which order (the stock's rule: a client runs `shared`, then `client`, then `server`
/// when it hosts; a dedicated server runs `shared`, then `server` and never `client`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SessionKind {
	Client { hosting: bool },
	DedicatedServer,
}

impl SessionKind {
	/// The passes of the session in the order they run.
	pub fn passes(self) -> Vec<Role> {
		match self {
			SessionKind::Client { hosting: false } => vec![Role::Shared, Role::Client],
			SessionKind::Client { hosting: true } => {
				vec![Role::Shared, Role::Client, Role::Server]
			}
			SessionKind::DedicatedServer => vec![Role::Shared, Role::Server],
		}
	}
}
