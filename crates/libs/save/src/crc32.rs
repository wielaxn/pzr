//! CRC-32 (the zlib / IEEE polynomial) that guards each chunk file.

const REFLECTED_POLYNOMIAL: u32 = 0xEDB8_8320;

const fn build_table() -> [u32; 256] {
	let mut table = [0u32; 256];
	let mut index = 0;
	while index < 256 {
		let mut value = index as u32;
		let mut bit = 0;
		while bit < 8 {
			value = if value & 1 != 0 {
				(value >> 1) ^ REFLECTED_POLYNOMIAL
			} else {
				value >> 1
			};
			bit += 1;
		}
		table[index] = value;
		index += 1;
	}
	table
}

static TABLE: [u32; 256] = build_table();

/// The CRC-32 of `data`.
pub fn crc32(data: &[u8]) -> u32 {
	let mut crc = !0u32;
	for &byte in data {
		crc = TABLE[((crc ^ byte as u32) & 0xFF) as usize] ^ (crc >> 8);
	}
	!crc
}

#[cfg(test)]
mod tests {
	use super::crc32;

	#[test]
	fn matches_the_published_check_value() {
		// The standard CRC-32 check string.
		assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
	}

	#[test]
	fn empty_input_is_zero() {
		assert_eq!(crc32(b""), 0);
	}
}
