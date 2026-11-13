//! Numbers with a comma between the thousands, as the stock writes the `st:` field (spec LG11).

/// `449350852` becomes `449,350,852`.
pub fn with_thousands(value: u64) -> String {
	let digits = value.to_string();
	let mut out = String::with_capacity(digits.len() + digits.len() / 3);
	for (index, digit) in digits.chars().enumerate() {
		if index > 0 && (digits.len() - index).is_multiple_of(3) {
			out.push(',');
		}
		out.push(digit);
	}
	out
}

#[cfg(test)]
mod tests {
	use super::with_thousands;

	#[test]
	fn groups_of_three() {
		assert_eq!(with_thousands(0), "0");
		assert_eq!(with_thousands(999), "999");
		assert_eq!(with_thousands(1_000), "1,000");
		assert_eq!(with_thousands(449_350_852), "449,350,852");
	}
}
