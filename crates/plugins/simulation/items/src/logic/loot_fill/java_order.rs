//! The order in which a set of named lists is scanned for the pick (spec: sim/loot-decay.md L7, quirk Q120): the order of a default hash map keyed by
//! the list's name, which is the bucket order of the string hash and, within a bucket, the order the names were put in.

/// The number of buckets such a map starts with.
const INITIAL_BUCKETS: usize = 16;
/// The map doubles when it holds more than this share of its buckets (three quarters).
const LOAD_NUMERATOR: usize = 3;
const LOAD_DENOMINATOR: usize = 4;
/// The multiplier of the string hash.
const HASH_MULTIPLIER: u32 = 31;
/// The map mixes the high half of the hash into the low half by this shift.
const HASH_SPREAD_SHIFT: u32 = 16;

/// The hash of a text: `31 x hash + unit` over its UTF-16 units, in 32 bits.
fn string_hash(text: &str) -> u32 {
	text.encode_utf16()
		.fold(0u32, |hash, unit| hash.wrapping_mul(HASH_MULTIPLIER).wrapping_add(u32::from(unit)))
}

/// The bucket of a name in a map of `buckets` buckets.
fn bucket_of(
	name: &str,
	buckets: usize,
) -> usize {
	let hash = string_hash(name);
	((hash ^ (hash >> HASH_SPREAD_SHIFT)) as usize) & (buckets - 1)
}

/// The positions of `names` (put into the map in this order, a repeated name once) in the order the map lists them.
pub fn scan_order(names: &[&str]) -> Vec<usize> {
	let mut kept: Vec<usize> = Vec::with_capacity(names.len());
	let mut buckets = INITIAL_BUCKETS;
	for (at, name) in names.iter().enumerate() {
		if kept.iter().any(|&earlier| names[earlier] == *name) {
			continue;
		}
		kept.push(at);
		if kept.len() > buckets * LOAD_NUMERATOR / LOAD_DENOMINATOR {
			buckets *= 2;
		}
	}
	let mut order = kept;
	order.sort_by_key(|&at| bucket_of(names[at], buckets));
	order
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn the_string_hash_is_the_one_of_the_standard_library_of_the_original() {
		assert_eq!(string_hash(""), 0);
		assert_eq!(string_hash("a"), 97);
		assert_eq!(string_hash("ab"), 97 * 31 + 98);
	}

	#[test]
	fn names_are_listed_by_bucket_and_ties_by_insertion() {
		// "a" is in bucket 1 (97 & 15), "b" in 2, "q" (113 & 15) in 1 as well: a before q by insertion order.
		let order = scan_order(&["q", "b", "a"]);
		let listed: Vec<&str> = order.iter().map(|&at| ["q", "b", "a"][at]).collect();
		assert_eq!(listed, vec!["q", "a", "b"]);
	}

	#[test]
	fn a_repeated_name_is_listed_once() {
		assert_eq!(scan_order(&["a", "a"]).len(), 1);
	}

	#[test]
	fn the_map_doubles_after_twelve_names() {
		let names: Vec<String> = (0..13).map(|n| format!("n{n}")).collect();
		let borrowed: Vec<&str> = names.iter().map(String::as_str).collect();
		let order = scan_order(&borrowed);
		assert_eq!(order.len(), 13);
		let buckets: Vec<usize> = order.iter().map(|&at| bucket_of(&names[at], 32)).collect();
		assert!(buckets.windows(2).all(|pair| pair[0] <= pair[1]));
	}
}
