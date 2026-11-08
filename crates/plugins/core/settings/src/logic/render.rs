//! Text for people: `explain` for one switch and `list` for all of them. The debug console and the tool example
//! print these.

use crate::logic::resolve::{Reason, ResolvedSettings, ResolvedSwitch};

impl ResolvedSettings {
	/// The value of one switch and the rule that decided it, or `None` for an unknown slug.
	pub fn explain(
		&self,
		slug: &str,
	) -> Option<String> {
		self.get(slug).map(explain_switch)
	}

	/// One aligned line per switch: slug, id, value, kind, scope, namespace, description.
	pub fn list(&self) -> String {
		let rows: Vec<[String; 7]> = self.switches.iter().map(list_row).collect();
		let widths: Vec<usize> = (0..6)
			.map(|column| rows.iter().map(|row| row[column].len()).max().unwrap_or(0))
			.collect();
		let mut text = String::new();
		for row in &rows {
			for (column, width) in widths.iter().enumerate() {
				text.push_str(&format!("{:<width$}  ", row[column]));
			}
			text.push_str(&row[6]);
			text.push('\n');
		}
		text
	}
}

fn list_row(switch: &ResolvedSwitch) -> [String; 7] {
	let decl = &switch.decl;
	let restart = if decl.restart_required {
		" (restart required)"
	} else {
		""
	};
	[
		decl.slug.to_owned(),
		decl.registry_id.to_owned(),
		switch.value.to_string(),
		decl.kind.name().to_owned(),
		decl.scope.name().to_owned(),
		decl.namespace.to_owned(),
		format!("{}{restart}", decl.description),
	]
}

fn explain_switch(switch: &ResolvedSwitch) -> String {
	let decl = &switch.decl;
	let restart = if decl.restart_required {
		", restart required"
	} else {
		""
	};
	format!(
		"{slug} ({id}) = {value}\n  {description}\n  {kind}, {scope}{restart}, namespace {namespace}\n  decided by: {why}\n",
		slug = decl.slug,
		id = decl.registry_id,
		value = switch.value,
		description = decl.description,
		kind = decl.kind.name(),
		scope = decl.scope.name(),
		namespace = decl.namespace,
		why = explain_reason(switch),
	)
}

fn explain_reason(switch: &ResolvedSwitch) -> String {
	let decl = &switch.decl;
	match &switch.reason {
		Reason::Override {
			origin,
		} => format!("the {origin} sets this switch directly"),
		Reason::Rule {
			rule,
		} => {
			let (verb, setting) = if rule.include {
				("includes", "reproduces the original")
			} else {
				("excludes", "takes the clean value")
			};
			format!(
				"{origin} {verb} `{rule_ns}`, the deepest rule covering `{leaf}`; a {kind} there {setting}",
				origin = rule.origin,
				rule_ns = rule.namespace,
				leaf = decl.namespace,
				kind = decl.kind.name(),
			)
		}
		Reason::NoRule => {
			format!("no include covers `{}`, so the clean value applies", decl.namespace)
		}
		Reason::ServerValue => "the server decides this server-wide switch".to_owned(),
		Reason::StockServer => {
			"a stock server decides this server-wide switch and plays the original's rules"
				.to_owned()
		}
	}
}
