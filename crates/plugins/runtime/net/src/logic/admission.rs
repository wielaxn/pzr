//! The refusal checks of a login that need no account book (spec login-handshake L12).

use pz_protocol::messages::login::Login;

use crate::types::options::ServerOptions;
use crate::types::refusal::Refusal;

/// Authentication type 2: a login that needs no password (spec L2.4, source only).
const AUTH_TYPE_NO_PASSWORD: i32 = 2;

/// The first check: the client's version string equals the server's after trimming.
pub fn check_version(
	options: &ServerOptions,
	login: &Login,
) -> Result<(), Refusal> {
	if login.client_version.trim() == options.version.trim() {
		return Ok(());
	}
	Err(Refusal::VersionMismatch {
		client: login.client_version.clone(),
		server: options.version.clone(),
	})
}

/// The name has to be ASCII unless the server allows more, and it cannot be empty.
pub fn check_name(
	options: &ServerOptions,
	user: &str,
) -> Result<(), Refusal> {
	if !options.allow_non_ascii_names && !user.is_ascii() {
		return Err(Refusal::NonAsciiCharacters);
	}
	if user.is_empty() {
		return Err(Refusal::InvalidUsername);
	}
	Ok(())
}

/// A login needs a password unless it says it needs none.
pub fn needs_password(login: &Login) -> bool {
	login.auth_type != AUTH_TYPE_NO_PASSWORD
}
