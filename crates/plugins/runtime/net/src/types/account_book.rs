//! The accounts of the server and the users connected now, in memory.
//!
//! The server never sees a plain password. The field the client sends is the bcrypt of the hex MD5 (spec login-handshake L3) and the
//! server stores and compares it as received, so checking a password is comparing two strings.

use std::collections::{BTreeMap, BTreeSet};

use pz_protocol::messages::login::Login;

use crate::logic::admission::{check_name, check_version, needs_password};
use crate::types::options::ServerOptions;
use crate::types::refusal::Refusal;

/// The accounts of the server and the users connected now (a resource).
#[derive(Debug, Default)]
pub struct AccountBook {
	password_fields: BTreeMap<String, String>,
	online: BTreeSet<String>,
}

impl AccountBook {
	/// Users connected now.
	pub fn online_count(&self) -> usize {
		self.online.len()
	}

	/// Names of the users connected now.
	pub fn online_users(&self) -> impl Iterator<Item = &str> {
		self.online.iter().map(String::as_str)
	}

	/// True when the account exists.
	pub fn has_account(
		&self,
		user: &str,
	) -> bool {
		self.password_fields.contains_key(user)
	}

	/// Checks a login in the order the stock server does: version, then the account, then a duplicate connection, then a full server
	/// (spec L12). On success the user counts as connected and the trimmed name is returned.
	pub fn admit(
		&mut self,
		options: &ServerOptions,
		login: &Login,
	) -> Result<String, Refusal> {
		check_version(options, login)?;
		let user = login.username.trim().to_owned();
		self.check_account(options, &user, login)?;
		if self.online.contains(&user) {
			return Err(Refusal::AlreadyConnected);
		}
		if self.online.len() >= options.max_players {
			return Err(Refusal::ServerFull);
		}
		self.online.insert(user.clone());
		Ok(user)
	}

	/// The user left.
	pub fn release(
		&mut self,
		user: &str,
	) {
		self.online.remove(user);
	}

	fn check_account(
		&mut self,
		options: &ServerOptions,
		user: &str,
		login: &Login,
	) -> Result<(), Refusal> {
		check_name(options, user)?;
		if self.differs_only_in_case(user) {
			return Err(Refusal::InvalidUsername);
		}
		let needs_password = needs_password(login);
		if needs_password && login.password_hash.is_empty() {
			return Err(Refusal::UserPasswordRequired);
		}
		match self.password_fields.get(user) {
			Some(stored) if needs_password && stored != &login.password_hash => {
				Err(Refusal::InvalidUsernamePassword)
			}
			Some(_) => Ok(()),
			None if options.open => {
				self.password_fields.insert(user.to_owned(), login.password_hash.clone());
				Ok(())
			}
			None => Err(Refusal::UnknownUsername),
		}
	}

	fn differs_only_in_case(
		&self,
		user: &str,
	) -> bool {
		self.password_fields.keys().any(|known| known != user && known.eq_ignore_ascii_case(user))
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	fn login(
		user: &str,
		password: &str,
	) -> Login {
		Login {
			username: user.to_owned(),
			password_hash: password.to_owned(),
			client_version: "42.22.0".to_owned(),
			auth_type: 1,
		}
	}

	fn admit(
		book: &mut AccountBook,
		user: &str,
		password: &str,
	) -> Result<String, Refusal> {
		book.admit(&ServerOptions::default(), &login(user, password))
	}

	#[test]
	fn a_new_name_makes_an_account_and_the_same_password_field_gets_in_again() {
		let mut book = AccountBook::default();
		assert_eq!(admit(&mut book, "ann", "hash-a"), Ok("ann".to_owned()));
		book.release("ann");
		assert_eq!(admit(&mut book, "ann", "hash-a"), Ok("ann".to_owned()));
	}

	#[test]
	fn another_password_field_for_an_existing_account_is_refused() {
		let mut book = AccountBook::default();
		admit(&mut book, "ann", "hash-a").unwrap();
		book.release("ann");
		assert_eq!(admit(&mut book, "ann", "other"), Err(Refusal::InvalidUsernamePassword));
	}

	#[test]
	fn an_empty_password_field_is_refused_before_the_account_is_looked_up() {
		let mut book = AccountBook::default();
		assert_eq!(admit(&mut book, "ann", ""), Err(Refusal::UserPasswordRequired));
		assert!(!book.has_account("ann"));
	}

	#[test]
	fn a_user_who_is_connected_cannot_log_in_twice() {
		let mut book = AccountBook::default();
		admit(&mut book, "ann", "hash-a").unwrap();
		assert_eq!(admit(&mut book, "ann", "hash-a"), Err(Refusal::AlreadyConnected));
	}

	#[test]
	fn a_version_mismatch_is_checked_first_and_names_both_versions() {
		let mut book = AccountBook::default();
		let mut old = login("ann", "");
		old.client_version = "41.78.16".to_owned();
		let refusal = book.admit(&ServerOptions::default(), &old).unwrap_err();
		assert_eq!(refusal.reason_text(), "ClientVersionMismatch##41.78.16##42.22.0");
	}

	#[test]
	fn a_closed_server_refuses_a_name_it_does_not_know() {
		let mut book = AccountBook::default();
		let options = ServerOptions {
			open: false,
			..ServerOptions::default()
		};
		assert_eq!(book.admit(&options, &login("ann", "hash")), Err(Refusal::UnknownUsername));
	}

	#[test]
	fn the_player_limit_refuses_the_next_player() {
		let mut book = AccountBook::default();
		let options = ServerOptions {
			max_players: 1,
			..ServerOptions::default()
		};
		book.admit(&options, &login("ann", "a")).unwrap();
		assert_eq!(book.admit(&options, &login("bob", "b")), Err(Refusal::ServerFull));
	}

	#[test]
	fn a_name_that_differs_only_in_letter_case_is_invalid() {
		let mut book = AccountBook::default();
		admit(&mut book, "Ann", "a").unwrap();
		book.release("Ann");
		assert_eq!(admit(&mut book, "ann", "a"), Err(Refusal::InvalidUsername));
	}
}
