//! Packet type ids the session sends or reacts to (`spec/protocol/packet-ids.tsv`).

/// Checksum report and verdict.
pub const CHECKSUM: u16 = 0;
/// Login.
pub const LOGIN: u16 = 1;
/// Login queue request and answer.
pub const LOGIN_QUEUE: u16 = 2;
/// Login queue done.
pub const LOGIN_QUEUE_DONE: u16 = 3;
/// Saved character request and answer.
pub const LOAD_PROFILE: u16 = 4;
/// Create player request and answer.
pub const CREATE_PLAYER: u16 = 5;
/// Player connect request.
pub const PLAYER_CONNECT: u16 = 6;
/// Connected player answer.
pub const PLAYER_CONNECTED: u16 = 7;
/// Player update, reliable form.
pub const PLAYER_UPDATE: u16 = 13;
/// One piece of chunk data.
pub const CHUNK_DATA: u16 = 40;
/// A list of chunk requests.
pub const CHUNK_REQUESTS: u16 = 41;
/// Chunks the server will not send again.
pub const CHUNKS_NOT_REQUIRED: u16 = 42;
/// Data set download.
pub const DATA_DOWNLOAD: u16 = 43;
/// Chunk not ready on the server.
pub const CHUNK_NOT_READY: u16 = 44;
/// Character state change.
pub const CHARACTER_STATE: u16 = 87;
/// Time sync.
pub const TIME_SYNC: u16 = 100;
/// Access denied.
pub const ACCESS_DENIED: u16 = 102;
/// The server removes the client.
pub const KICKED: u16 = 115;
/// Spawn region table.
pub const SPAWN_REGION: u16 = 117;
/// Scoreboard request.
pub const SCOREBOARD: u16 = 187;
/// Iso-region data, server to client.
pub const ISO_REGION_DATA: u16 = 193;
/// Iso-region full update request.
pub const ISO_REGION_REQUEST: u16 = 194;
/// Client Lua command.
pub const CLIENT_COMMAND: u16 = 198;
/// Mod data request.
pub const MOD_DATA_REQUEST: u16 = 208;
/// Skill levels.
pub const SKILL_LEVELS: u16 = 209;
/// Equipped radio frequencies.
pub const RADIO_FREQUENCIES: u16 = 210;
/// Chunk object state reply, server to client.
pub const CHUNK_STATE_REPLY: u16 = 215;
/// Chunk object state request.
pub const CHUNK_STATE_REQUEST: u16 = 216;
/// Fishing data request.
pub const FISHING_DATA_REQUEST: u16 = 218;
/// Radio data request.
pub const RADIO_DATA_REQUEST: u16 = 294;
