//! Values that must never reach a log: passwords, tokens, and (by default in reports) names. Registered once, hidden everywhere.

use std::borrow::Cow;
use std::sync::RwLock;

/// What a hidden value is replaced with.
pub const REDACTED: &str = "<redacted>";

/// The list of values to hide; every message passes through it before any sink sees it.
#[derive(Debug, Default)]
pub struct Redactor {
	secrets: RwLock<Vec<String>>,
}

impl Redactor {
	/// Hides `value` in every later message. An empty value is ignored.
	pub fn register(&self, value: &str) {
		if value.is_empty() {
			return;
		}
		let mut secrets = self.secrets.write().unwrap_or_else(|e| e.into_inner());
		if !secrets.iter().any(|s| s == value) {
			secrets.push(value.to_owned());
		}
	}

	/// The text with every registered value replaced; the same text, borrowed, when there is nothing to hide.
	pub fn apply<'a>(&self, text: &'a str) -> Cow<'a, str> {
		let secrets = self.secrets.read().unwrap_or_else(|e| e.into_inner());
		let mut out = Cow::Borrowed(text);
		for secret in secrets.iter() {
			if out.contains(secret.as_str()) {
				out = Cow::Owned(out.replace(secret.as_str(), REDACTED));
			}
		}
		out
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn a_registered_value_is_hidden_wherever_it_appears() {
		let redactor = Redactor::default();
		redactor.register("hunter2");
		assert_eq!(
			redactor.apply("login hunter2 ok, again hunter2"),
			"login <redacted> ok, again <redacted>"
		);
	}

	#[test]
	fn text_without_secrets_is_not_copied() {
		let redactor = Redactor::default();
		redactor.register("hunter2");
		assert!(matches!(redactor.apply("nothing here"), Cow::Borrowed(_)));
	}

	#[test]
	fn an_empty_value_hides_nothing() {
		let redactor = Redactor::default();
		redactor.register("");
		assert_eq!(redactor.apply("abc"), "abc");
	}
}
