//! The server-wide split. The server resolves its settings and sends the values of its server-wide switches to a
//! joining client; the client uses them and never overrides them. Client-local switches stay the client's own.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::logic::error::SettingsError;
use crate::logic::layer::Layer;
use crate::logic::profile::Profile;
use crate::logic::registry::Registry;
use crate::logic::resolve::{Reason, ResolvedSettings, resolve};
use crate::logic::switch::SwitchScope;

/// The values of the server-wide switches, by slug. Plain data for the network layer to carry.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ServerSwitchValues {
	/// Slug to value.
	pub values: BTreeMap<String, bool>,
}

impl ResolvedSettings {
	/// The server-wide switches, ready to send to joining clients.
	pub fn server_values(&self) -> ServerSwitchValues {
		let values = self
			.switches()
			.iter()
			.filter(|s| s.decl.scope == SwitchScope::ServerWide)
			.map(|s| (s.decl.slug.to_owned(), s.value))
			.collect();
		ServerSwitchValues {
			values,
		}
	}
}

/// Resolves the layers for a client that has joined a server. Client-local switches resolve from the layers as
/// usual. Server-wide switches take the server's value whatever the client's layers say. With `None` (a stock
/// server, which sends nothing) they take the value that reproduces the original, because the client cannot
/// change that server's rules and must not predict differently.
pub fn resolve_as_client(
	registry: &Registry,
	custom_profiles: &[Profile],
	layers: &[Layer],
	server: Option<&ServerSwitchValues>,
) -> Result<ResolvedSettings, SettingsError> {
	if let Some(sent) = server {
		refuse_unknown_server_switches(registry, sent)?;
	}
	let mut settings = resolve(registry, custom_profiles, layers)?;
	for switch in &mut settings.switches {
		if switch.decl.scope != SwitchScope::ServerWide {
			continue;
		}
		match server {
			Some(sent) => {
				let slug = switch.decl.slug;
				switch.value =
					*sent.values.get(slug).ok_or_else(|| SettingsError::MissingServerSwitch {
						slug: slug.to_owned(),
					})?;
				switch.reason = Reason::ServerValue;
			}
			None => {
				switch.value = switch.decl.kind.faithful_value();
				switch.reason = Reason::StockServer;
			}
		}
	}
	Ok(settings)
}

fn refuse_unknown_server_switches(
	registry: &Registry,
	sent: &ServerSwitchValues,
) -> Result<(), SettingsError> {
	let is_server_wide = |slug: &String| {
		registry.find(slug).is_some_and(|decl| decl.scope == SwitchScope::ServerWide)
	};
	match sent.values.keys().find(|slug| !is_server_wide(slug)) {
		Some(slug) => Err(SettingsError::UnknownServerSwitch {
			slug: slug.clone(),
		}),
		None => Ok(()),
	}
}
