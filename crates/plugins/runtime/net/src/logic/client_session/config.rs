//! What a client session needs to know before it connects.

use std::net::SocketAddrV4;

use crate::logic::client_session::character::CharacterSpec;
use crate::logic::client_session::movement::WALK_SPEED_TILES_PER_SECOND;
use crate::logic::transport::Settings;
use crate::types::clock::Millis;

/// The client version string of the pinned build (spec L2.3: the game version with `.0` appended).
pub const CLIENT_VERSION: &str = "42.22.0";
/// Authentication type of every observed login (spec L2.4).
pub const AUTH_TYPE_PASSWORD: i32 = 1;
/// Chunks across of the client's grid (spec L11: 13 in cap12).
pub const DEFAULT_VIEW_RANGE: u8 = 13;
/// Median gap of player updates while standing in cap12 (0.4 s).
const PLAYER_UPDATE_IDLE: Millis = 400;
/// Gap of player updates while walking (the bot's rule, 0.2 s).
const PLAYER_UPDATE_MOVING: Millis = 200;

/// The three digests of the checksum report (spec checksum-and-loss C1 to C3), 32 hex characters each.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChecksumDigests {
	/// Digest of the Lua files.
	pub lua: String,
	/// Digest of the script files.
	pub script: String,
	/// Digest of the animation files.
	pub animation: String,
}

/// Settings of a [`crate::logic::client_session::ClientSession`].
#[derive(Debug, Clone)]
pub struct SessionConfig {
	/// The server.
	pub server: SocketAddrV4,
	/// A 64-bit value chosen for this connection.
	pub guid: u64,
	/// User name.
	pub user: String,
	/// The password field as sent (see [`crate::logic::client_session::password::password_field`]), or empty.
	pub password_field: String,
	/// Client version string; the server compares it for equality (spec L2.3).
	pub client_version: String,
	/// The character to create when the account has none in the slot.
	pub character: CharacterSpec,
	/// Chunks across of the grid asked for around the player.
	pub view_range: u8,
	/// Send the checksum report with these digests; `None` sends none (the stock server let a bot in without it).
	pub checksums: Option<ChecksumDigests>,
	/// Ask for the map chunks around the player once in the world.
	pub request_chunks: bool,
	/// Gap of player updates while standing.
	pub update_idle: Millis,
	/// Gap of player updates while walking.
	pub update_moving: Millis,
	/// Walking speed in tiles per second.
	pub walk_speed: f64,
	/// Transport timers.
	pub transport: Settings,
}

impl SessionConfig {
	/// A login for `user` with an already-hashed password field and the stock defaults.
	pub fn new(
		server: SocketAddrV4,
		guid: u64,
		user: &str,
		password_field: &str,
	) -> Self {
		Self {
			server,
			guid,
			user: user.to_owned(),
			password_field: password_field.to_owned(),
			client_version: CLIENT_VERSION.to_owned(),
			character: CharacterSpec::default(),
			view_range: DEFAULT_VIEW_RANGE,
			checksums: None,
			request_chunks: true,
			update_idle: PLAYER_UPDATE_IDLE,
			update_moving: PLAYER_UPDATE_MOVING,
			walk_speed: WALK_SPEED_TILES_PER_SECOND,
			transport: Settings::client(),
		}
	}
}
