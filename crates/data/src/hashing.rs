//! The hash orders and hashes script data is listed and versioned by: the hash-table order of names (spec
//! item-derived-properties.md R1, C4; craft-recipes.md O1, T2; fluids.md F11), registry ids (R1) and script versions
//! (R3).

/// Smallest table size of the hash-table order (R1, C4).
const MIN_TABLE_SIZE: usize = 16;
/// A table grows (doubles) while it is more than this full (R1, C4): count <= size * 3 / 4.
const LOAD_NUMERATOR: usize = 3;
const LOAD_DENOMINATOR: usize = 4;
/// Multiplier of the string hash (R1: the usual 31-based string hash over UTF-16 code units).
const STRING_HASH_MULTIPLIER: u32 = 31;

/// MurmurHash64A parameters and the script version seed (R3).
const MURMUR_MULTIPLIER: u64 = 0xc6a4_a793_5bd1_e995;
const MURMUR_SHIFT: u32 = 47;
const SCRIPT_VERSION_SEED: u64 = 0xE17A_1465;

/// R1: the 32-bit hash of a text: sum of its UTF-16 code units times powers of 31, modulo 2^32.
pub fn string_hash(text: &str) -> u32 {
    text.encode_utf16().fold(0u32, |hash, unit| {
        hash.wrapping_mul(STRING_HASH_MULTIPLIER)
            .wrapping_add(u32::from(unit))
    })
}

/// R1: the table size for `count` keys: the smallest power of two, at least 16, with count <= 0.75 * size.
pub fn table_size_for(count: usize) -> usize {
    let mut size = MIN_TABLE_SIZE;
    while count * LOAD_DENOMINATOR > size * LOAD_NUMERATOR {
        size *= 2;
    }
    size
}

/// R1: the bucket of a hash in a table of `size` (a power of two): the hash with its high half folded into the
/// low half, masked.
fn bucket_of(hash: u32, size: usize) -> usize {
    let spread = hash ^ (hash >> 16);
    spread as usize & (size - 1)
}

/// R1, C4, O1: the indices of `keys` (given in insertion order) in hash-table order: ascending bucket, ties in
/// insertion order.
pub fn hash_table_order(keys: &[&str]) -> Vec<usize> {
    let hashes: Vec<u32> = keys.iter().map(|key| string_hash(key)).collect();
    hash_table_order_of_hashes(&hashes)
}

/// T2: the same order for keys whose hash values are given (measured tag hashes).
pub fn hash_table_order_of_hashes(hashes: &[u32]) -> Vec<usize> {
    let size = table_size_for(hashes.len());
    let mut order: Vec<usize> = (0..hashes.len()).collect();
    order.sort_by_key(|&i| bucket_of(hashes[i], size));
    order
}

/// O1: `names` (first-met order) rearranged into hash-table order.
pub fn in_hash_order<T: AsRef<str>>(names: &[T]) -> Vec<usize> {
    let keys: Vec<&str> = names.iter().map(AsRef::as_ref).collect();
    hash_table_order(&keys)
}

/// R1: registry ids for full types listed in the order they were first seen; `ids[i]` is the id of `seen[i]`.
pub fn registry_ids(seen: &[&str]) -> Vec<u32> {
    let mut ids = vec![0; seen.len()];
    for (id, index) in hash_table_order(seen).into_iter().enumerate() {
        ids[index] = u32::try_from(id).unwrap_or(u32::MAX);
    }
    ids
}

/// R3: the script version of a script object: MurmurHash64A of its full name followed by each definition's source
/// id and body text, read as a signed 64-bit number.
pub fn script_version(full_type: &str, bodies: &[(String, String)]) -> i64 {
    let mut bytes = Vec::with_capacity(
        full_type.len() + bodies.iter().map(|(s, b)| s.len() + b.len()).sum::<usize>(),
    );
    bytes.extend_from_slice(full_type.as_bytes());
    for (source_id, body) in bodies {
        bytes.extend_from_slice(source_id.as_bytes());
        bytes.extend_from_slice(body.as_bytes());
    }
    murmur_hash_64a(&bytes, SCRIPT_VERSION_SEED) as i64
}

/// MurmurHash64A (Austin Appleby, public domain): little-endian 8-byte blocks.
pub fn murmur_hash_64a(bytes: &[u8], seed: u64) -> u64 {
    let m = MURMUR_MULTIPLIER;
    let mut hash = seed ^ (bytes.len() as u64).wrapping_mul(m);
    let (blocks, tail) = bytes.as_chunks::<8>();
    for block in blocks {
        let mut k = u64::from_le_bytes(*block);
        k = k.wrapping_mul(m);
        k ^= k >> MURMUR_SHIFT;
        k = k.wrapping_mul(m);
        hash ^= k;
        hash = hash.wrapping_mul(m);
    }
    if !tail.is_empty() {
        for (i, &byte) in tail.iter().enumerate() {
            hash ^= u64::from(byte) << (8 * i);
        }
        hash = hash.wrapping_mul(m);
    }
    hash ^= hash >> MURMUR_SHIFT;
    hash = hash.wrapping_mul(m);
    hash ^ (hash >> MURMUR_SHIFT)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn string_hash_is_the_31_based_hash_of_utf16_units() {
        assert_eq!(string_hash(""), 0);
        assert_eq!(string_hash("a"), 97);
        assert_eq!(string_hash("ab"), 97 * 31 + 98);
        // Characters outside the basic plane count as two code units.
        assert_eq!(string_hash("\u{1F600}"), 0xD83D * 31 + 0xDE00);
    }

    #[test]
    fn table_grows_past_three_quarters_full() {
        assert_eq!(table_size_for(0), 16);
        assert_eq!(table_size_for(12), 16);
        assert_eq!(table_size_for(13), 32);
        assert_eq!(table_size_for(5092), 8192);
        assert_eq!(table_size_for(6145), 16384);
    }

    #[test]
    fn registry_ids_follow_bucket_then_first_seen_order() {
        // In a table of 16, "b" (98) is in bucket 2 and "a" (97) in bucket 1; "q" (113) also lands in bucket 1.
        let ids = registry_ids(&["b", "q", "a"]);
        assert_eq!(ids, vec![2, 0, 1]);
    }

    #[test]
    fn murmur_of_nothing_with_seed_zero_is_zero_and_tail_bytes_matter() {
        assert_eq!(murmur_hash_64a(b"", 0), 0);
        assert_ne!(
            murmur_hash_64a(b"abcdefghi", 1),
            murmur_hash_64a(b"abcdefghj", 1)
        );
    }
}
