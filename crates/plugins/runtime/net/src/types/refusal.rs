//! Why a login is refused (spec login-handshake L12).

/// Why a login is refused. The text of each reason is what the client turns into a message (spec L12).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refusal {
	/// The client's version string differs from the server's.
	VersionMismatch {
		/// What the client sent.
		client: String,
		/// What the server runs.
		server: String,
	},
	/// The name has characters outside ASCII and the server does not allow them.
	NonAsciiCharacters,
	/// The name is empty, or differs from an existing account only in letter case.
	InvalidUsername,
	/// The account does not exist and the server is closed.
	UnknownUsername,
	/// The password field is empty.
	UserPasswordRequired,
	/// The account exists with another password field.
	InvalidUsernamePassword,
	/// The user is connected already.
	AlreadyConnected,
	/// The server holds as many players as it allows.
	ServerFull,
}

impl Refusal {
	/// The reason string of the access-denied packet: `Code` or `Code##arg##arg` (spec L12).
	pub fn reason_text(&self) -> String {
		match self {
			Self::VersionMismatch {
				client,
				server,
			} => {
				format!("ClientVersionMismatch##{client}##{server}")
			}
			Self::NonAsciiCharacters => "NonAsciiCharacters".to_owned(),
			Self::InvalidUsername => "InvalidUsername".to_owned(),
			Self::UnknownUsername => "UnknownUsername".to_owned(),
			Self::UserPasswordRequired => "UserPasswordRequired".to_owned(),
			Self::InvalidUsernamePassword => "InvalidUsernamePassword".to_owned(),
			Self::AlreadyConnected => "AlreadyConnected".to_owned(),
			Self::ServerFull => "ServerFull".to_owned(),
		}
	}
}
