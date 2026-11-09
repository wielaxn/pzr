//! The declarations of every plugin that owns a switch, a number or a key action. This is the only list: a plugin that gets a new
//! setting declares it in its own crate, and a new owner is added here.

use pz_camera::logic::client_keys::CLIENT_KEYS;
use pz_camera::logic::rules::CAMERA_SWITCHES;
use pz_camera::logic::stock_keys::STOCK_KEY_DECLS;
use pz_player::logic::rules::{PLAYER_NUMBERS, PLAYER_SWITCHES};
use pz_render_shared::switches::{NUMBERS as RENDER_NUMBERS, SWITCHES as RENDER_SWITCHES};
use pz_settings::{KeyDecl, NumberDecl, StockKeyDecl, SwitchDecl};

/// The switches of every owner: the renderer (the stock picture's quirks and the look choices, the tree fade, the characters), the
/// camera (Q280, Q281), the player (the wall clearance, the control options).
pub const SWITCH_OWNERS: &[&[SwitchDecl]] = &[RENDER_SWITCHES, CAMERA_SWITCHES, PLAYER_SWITCHES];

/// The numbers of every owner: the tree fade's lengths and the wall clearance's distance.
pub const NUMBER_OWNERS: &[&[NumberDecl]] = &[RENDER_NUMBERS, PLAYER_NUMBERS];

/// The key actions of every owner: the client's (the ones the stock has no binding for).
pub const KEY_OWNERS: &[&[KeyDecl]] = &[CLIENT_KEYS];

/// The key actions the stock binds in its own file (`Lua/keysB42.ini`): not declared with keys of ours, only accepted as `key.NAME=KEY`
/// for one run.
pub const STOCK_KEY_OWNERS: &[&[StockKeyDecl]] = &[STOCK_KEY_DECLS];
