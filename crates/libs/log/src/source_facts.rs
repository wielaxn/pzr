//! The facts of a call site read from the compiler's path of a function declared inside it: the function, the type and the trait.

/// The marker the macros declare inside a call site; its path ends with this name.
pub const MARKER_FN: &str = "__pz_here";

const CLOSURE_SEGMENT: &str = "{{closure}}";
const TRAIT_SEPARATOR: &str = " as ";

/// Function, type and trait of the place a log call stands in. An empty string means "none".
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SourceFacts {
	/// The function the call is in (a closure counts as its enclosing function).
	pub function: String,
	/// The type of the `impl` block the function is in, without its path; empty for a free function.
	pub type_name: String,
	/// The trait of the `impl` block, without its path; empty outside a trait impl.
	pub trait_name: String,
}

impl SourceFacts {
	/// Reads the facts from the path `type_name_of_val` gives for the marker function: `krate::module::Type::method::__pz_here`,
	/// `<krate::Type as krate::Trait>::method::__pz_here` or `krate::module::function::__pz_here`; `module_path` is the call's own
	/// module path, which is cut from the front of the first form.
	pub fn parse(marker_path: &str, module_path: &str) -> SourceFacts {
		let path = marker_path
			.strip_suffix(MARKER_FN)
			.and_then(|p| p.strip_suffix("::"))
			.unwrap_or(marker_path);
		match path.strip_prefix('<') {
			Some(rest) => parse_trait_impl(rest),
			None => parse_plain(path, module_path),
		}
	}
}

fn parse_trait_impl(after_open: &str) -> SourceFacts {
	let Some(close) = matching_close(after_open) else {
		return SourceFacts::default();
	};
	let (inside, tail) = (&after_open[..close], &after_open[close + 1..]);
	let (type_path, trait_path) = split_top_level(inside, TRAIT_SEPARATOR);
	SourceFacts {
		function: function_of(tail.strip_prefix("::").unwrap_or(tail)),
		type_name: last_path_segment(type_path).to_owned(),
		trait_name: last_path_segment(trait_path).to_owned(),
	}
}

fn parse_plain(path: &str, module_path: &str) -> SourceFacts {
	let below_module = path
		.strip_prefix(module_path)
		.and_then(|rest| rest.strip_prefix("::"))
		.unwrap_or(path);
	let mut segments: Vec<&str> = below_module.split("::").collect();
	while segments.last() == Some(&CLOSURE_SEGMENT) {
		segments.pop();
	}
	let function = segments.pop().unwrap_or_default().to_owned();
	let type_name = segments.pop().unwrap_or_default().to_owned();
	SourceFacts {
		function,
		type_name,
		trait_name: String::new(),
	}
}

/// The function name of what follows `>::` in a trait impl path: its first segment, closures aside.
fn function_of(tail: &str) -> String {
	tail.split("::")
		.find(|s| *s != CLOSURE_SEGMENT && !s.is_empty())
		.unwrap_or_default()
		.to_owned()
}

/// The index of the `>` that closes the `<` already consumed, counting nested brackets.
fn matching_close(text: &str) -> Option<usize> {
	let mut depth = 0usize;
	for (index, ch) in text.char_indices() {
		match ch {
			'<' => depth += 1,
			'>' if depth == 0 => return Some(index),
			'>' => depth -= 1,
			_ => {}
		}
	}
	None
}

/// Splits `text` at the first occurrence of `separator` that is not inside `<...>`.
fn split_top_level<'a>(text: &'a str, separator: &str) -> (&'a str, &'a str) {
	let mut depth = 0usize;
	for (index, ch) in text.char_indices() {
		match ch {
			'<' => depth += 1,
			'>' => depth = depth.saturating_sub(1),
			_ if depth == 0 && text[index..].starts_with(separator) => {
				return (&text[..index], &text[index + separator.len()..]);
			}
			_ => {}
		}
	}
	(text, "")
}

/// The last `::` segment of a path outside brackets: `krate::nav::Finder<_>` gives `Finder<_>`.
fn last_path_segment(path: &str) -> &str {
	let mut depth = 0usize;
	let mut start = 0;
	let bytes = path.as_bytes();
	let mut index = 0;
	while index < bytes.len() {
		match bytes[index] {
			b'<' => depth += 1,
			b'>' => depth = depth.saturating_sub(1),
			b':' if depth == 0 && bytes.get(index + 1) == Some(&b':') => {
				start = index + 2;
				index += 1;
			}
			_ => {}
		}
		index += 1;
	}
	&path[start..]
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn a_free_function() {
		let facts = SourceFacts::parse(
			"pz_nav::logic::search::find::__pz_here",
			"pz_nav::logic::search",
		);
		assert_eq!(
			facts,
			SourceFacts {
				function: "find".into(),
				..Default::default()
			}
		);
	}

	#[test]
	fn an_inherent_method_names_its_type() {
		let facts = SourceFacts::parse("pz_nav::Finder<_>::search::__pz_here", "pz_nav");
		assert_eq!(
			(
				facts.function.as_str(),
				facts.type_name.as_str(),
				facts.trait_name.as_str()
			),
			("search", "Finder<_>", "")
		);
	}

	#[test]
	fn a_trait_impl_names_type_and_trait() {
		let facts = SourceFacts::parse(
			"<pz_nav::Finder<_> as pz_nav::WorldView<u8>>::view::__pz_here",
			"pz_nav",
		);
		assert_eq!(facts.function, "view");
		assert_eq!(facts.type_name, "Finder<_>");
		assert_eq!(facts.trait_name, "WorldView<u8>");
	}

	#[test]
	fn a_closure_counts_as_its_function() {
		let facts = SourceFacts::parse(
			"pz_nav::Finder<_>::search::{{closure}}::{{closure}}::__pz_here",
			"pz_nav",
		);
		assert_eq!(
			(facts.function.as_str(), facts.type_name.as_str()),
			("search", "Finder<_>")
		);
		let facts = SourceFacts::parse("<a::T as a::Tr>::run::{{closure}}::__pz_here", "a");
		assert_eq!(facts.function, "run");
	}

	#[test]
	fn a_path_that_is_not_understood_gives_empty_facts() {
		assert_eq!(SourceFacts::parse("<broken", "a"), SourceFacts::default());
	}
}
