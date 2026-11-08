//! The error type of `pz-settings`. Every message names the thing that is wrong and where it came from.

use std::fmt;

/// Something wrong in a switch declaration, a profile, a settings file, a command-line override or the values a
/// server sent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SettingsError {
	/// A switch id, slug or namespace is not spelled the way the registry spells them.
	MalformedName {
		what: &'static str,
		text: String,
	},
	/// Two switches share a registry id.
	DuplicateSwitchId {
		id: String,
	},
	/// Two switches share a slug.
	DuplicateSwitchSlug {
		slug: String,
	},
	/// A switch sits outside the `faithful` namespace tree.
	SwitchOutsideRoot {
		slug: String,
		namespace: String,
	},
	/// A namespace in a profile, include or exclude list that no switch or built-in area uses.
	UnknownNamespace {
		namespace: String,
		origin: String,
		known: String,
	},
	/// A switch slug in an override that the registry does not declare.
	UnknownSwitch {
		slug: String,
		origin: String,
	},
	/// A profile name that is neither built in nor defined by the settings file.
	UnknownProfile {
		name: String,
		origin: String,
	},
	/// A profile defined by the settings file that reuses a built-in name or another profile's name.
	ProfileNameTaken {
		name: String,
	},
	/// One list includes and excludes the same namespace.
	ConflictingRule {
		namespace: String,
		origin: String,
	},
	/// The settings file is not valid TOML or does not have the expected keys.
	BadSettingsFile(String),
	/// A command-line `key=value` that cannot be read.
	BadOverride {
		text: String,
		reason: String,
	},
	/// The server's values name a switch this build does not have.
	UnknownServerSwitch {
		slug: String,
	},
	/// The server's values lack a server-wide switch this build has.
	MissingServerSwitch {
		slug: String,
	},
	/// An `audio.*` value that is not allowed (an unknown mode, a volume outside 0 to 1).
	BadAudioSetting {
		key: &'static str,
		value: String,
		reason: String,
		origin: String,
	},
}

impl fmt::Display for SettingsError {
	fn fmt(
		&self,
		f: &mut fmt::Formatter<'_>,
	) -> fmt::Result {
		match self {
			SettingsError::MalformedName {
				what,
				text,
			} => write!(
				f,
				"malformed {what} `{text}` (lowercase letters, digits and hyphens; ids are Q and digits, with an optional letter for a part; \
                 namespaces are such words joined by dots)"
			),
			SettingsError::DuplicateSwitchId {
				id,
			} => {
				write!(f, "two switches use the registry id {id}")
			}
			SettingsError::DuplicateSwitchSlug {
				slug,
			} => {
				write!(f, "two switches use the slug `{slug}`")
			}
			SettingsError::SwitchOutsideRoot {
				slug,
				namespace,
			} => write!(
				f,
				"switch `{slug}` is in namespace `{namespace}`, which is not under `faithful`"
			),
			SettingsError::UnknownNamespace {
				namespace,
				origin,
				known,
			} => write!(f, "unknown namespace `{namespace}` in {origin} (known: {known})"),
			SettingsError::UnknownSwitch {
				slug,
				origin,
			} => {
				write!(f, "unknown switch `{slug}` in {origin} (use the slug, as `list` shows it)")
			}
			SettingsError::UnknownProfile {
				name,
				origin,
			} => {
				write!(f, "unknown profile `{name}` in {origin}")
			}
			SettingsError::ProfileNameTaken {
				name,
			} => {
				write!(f, "profile name `{name}` is already taken (every profile has one name)")
			}
			SettingsError::ConflictingRule {
				namespace,
				origin,
			} => write!(f, "{origin} both includes and excludes namespace `{namespace}`"),
			SettingsError::BadSettingsFile(message) => write!(f, "settings file: {message}"),
			SettingsError::BadOverride {
				text,
				reason,
			} => {
				write!(f, "command-line override `{text}`: {reason}")
			}
			SettingsError::UnknownServerSwitch {
				slug,
			} => {
				write!(f, "the server sent switch `{slug}`, which this build does not have")
			}
			SettingsError::MissingServerSwitch {
				slug,
			} => {
				write!(f, "the server did not send the server-wide switch `{slug}`")
			}
			SettingsError::BadAudioSetting {
				key,
				value,
				reason,
				origin,
			} => write!(f, "{origin}: {key} = `{value}`: {reason}"),
		}
	}
}

impl std::error::Error for SettingsError {}
