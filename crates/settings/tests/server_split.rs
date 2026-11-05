//! Server-wide values go to joining clients; clients never override them.

mod common;

use common::*;
use pz_settings::{
	Reason, ServerSwitchValues, SettingsError, SwitchScope, load, load_layers, resolve_as_client,
};

#[test]
fn server_values_hold_exactly_the_server_wide_switches() {
	let registry = sample_registry();
	let settings = load(&registry, None, &["quirk-gamma-loot=false"]).unwrap();
	let values = settings.server_values();
	let server_wide: Vec<&str> = registry
		.switches()
		.iter()
		.filter(|s| s.scope == SwitchScope::ServerWide)
		.map(|s| s.slug)
		.collect();
	assert_eq!(
		values
			.values
			.keys()
			.map(String::as_str)
			.collect::<Vec<_>>()
			.len(),
		server_wide.len()
	);
	assert!(!values.values["quirk-gamma-loot"]);
	assert!(
		!values.values.contains_key("fix-delta-glare"),
		"client-local switches are not sent"
	);
}

#[test]
fn the_values_survive_serialisation() {
	let settings = load(&sample_registry(), None, NO_PAIRS).unwrap();
	let values = settings.server_values();
	let json = serde_json::to_string(&values).unwrap();
	assert_eq!(
		serde_json::from_str::<ServerSwitchValues>(&json).unwrap(),
		values
	);
}

#[test]
fn a_client_takes_the_servers_values_and_ignores_its_own_overrides() {
	let registry = sample_registry();
	let sent = load(&registry, None, &["profile=clean"])
		.unwrap()
		.server_values();
	let (profiles, layers) = load_layers(
		Some(
			"profile = \"faithful\"\n[switches]\nquirk-alpha-swing = true\nfix-delta-glare = true\n",
		),
		&["quirk-gamma-loot=true"],
	)
	.unwrap();
	let client = resolve_as_client(&registry, &profiles, &layers, Some(&sent)).unwrap();
	assert_eq!(
		client.value("quirk-alpha-swing"),
		Some(false),
		"the server said clean"
	);
	assert_eq!(client.value("quirk-gamma-loot"), Some(false));
	assert_eq!(
		client.get("quirk-alpha-swing").unwrap().reason,
		Reason::ServerValue
	);
	assert_eq!(
		client.value("fix-delta-glare"),
		Some(true),
		"client-local: the client's own choice"
	);
	assert_eq!(
		client.value("fix-stray-pixels"),
		Some(false),
		"client-local, from the faithful profile"
	);
}

#[test]
fn a_stock_server_gets_the_original_rules_for_server_wide_switches() {
	let registry = sample_registry();
	let (profiles, layers) = load_layers(Some("profile = \"clean\""), NO_PAIRS).unwrap();
	let client = resolve_as_client(&registry, &profiles, &layers, None).unwrap();
	assert_eq!(client.value("quirk-alpha-swing"), Some(true));
	assert_eq!(client.value("fix-eta-parse"), Some(false));
	assert_eq!(
		client.value("fix-delta-glare"),
		Some(true),
		"client-local stays clean"
	);
	assert_eq!(
		client.get("fix-eta-parse").unwrap().reason,
		Reason::StockServer
	);
}

#[test]
fn values_from_a_different_build_are_refused() {
	let registry = sample_registry();
	let (profiles, layers) = load_layers(None, NO_PAIRS).unwrap();
	let mut sent = load(&registry, None, NO_PAIRS).unwrap().server_values();
	sent.values.insert("quirk-from-the-future".into(), true);
	let error = resolve_as_client(&registry, &profiles, &layers, Some(&sent)).unwrap_err();
	assert!(
		matches!(error, SettingsError::UnknownServerSwitch { .. }),
		"{error}"
	);
	sent.values.remove("quirk-from-the-future");
	sent.values.remove("quirk-zeta-lag");
	let error = resolve_as_client(&registry, &profiles, &layers, Some(&sent)).unwrap_err();
	assert_eq!(
		error,
		SettingsError::MissingServerSwitch {
			slug: "quirk-zeta-lag".into()
		}
	);
	sent.values.insert("fix-delta-glare".into(), true);
	let error = resolve_as_client(&registry, &profiles, &layers, Some(&sent)).unwrap_err();
	assert!(
		matches!(error, SettingsError::UnknownServerSwitch { .. }),
		"a client-local switch is not the server's to send"
	);
}
