//! The world's random number generator.
//!
//! All simulation randomness comes from a [`WorldRng`] passed in by the caller; there is no global or
//! thread-local generator ([time and determinism](../../../docs/design/time-and-determinism.md), rules 1 and 2).
//! The generator does not try to match the original game's generator or draw order: parity for random behaviour
//! is statistical.
//!
//! The algorithm is xoshiro256++ (Blackman and Vigna, public domain reference at <https://prng.di.unimi.it/>),
//! seeded through SplitMix64 so that any 64-bit seed, including 0, gives a well-mixed state.
//!
//! **Per-worker streams.** A parallel phase gives each worker its own generator from
//! [`WorldRng::for_stream`]`(world_seed, stable_index)`, where the index is something that does not depend on
//! thread scheduling (an entity slot, a chunk id). The stream seed is the world seed combined with the
//! SplitMix64-mixed index, mixed once more, so neighbouring indices give unrelated streams and the same
//! `(world_seed, index)` pair always gives the same draws.

use crate::CoreError;

/// The SplitMix64 increment (the 64-bit golden ratio), from the public SplitMix64 description.
const SPLITMIX_GAMMA: u64 = 0x9E37_79B9_7F4A_7C15;

/// Bits of a 64-bit draw kept for a uniform `f64` in [0, 1): the width of an `f64` significand.
const F64_SIGNIFICAND_BITS: u32 = 53;

/// A seedable random number generator owned by the world or by one worker of a parallel phase.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorldRng {
    state: [u64; 4],
}

impl WorldRng {
    /// A generator whose whole sequence is fixed by `seed`.
    pub fn from_seed(seed: u64) -> WorldRng {
        let mut mixer = SplitMix64 { state: seed };
        WorldRng {
            state: [mixer.next(), mixer.next(), mixer.next(), mixer.next()],
        }
    }

    /// The generator of one parallel worker, derived from the world seed and a stable index (entity slot or
    /// chunk id), never from a thread number.
    pub fn for_stream(world_seed: u64, stable_index: u64) -> WorldRng {
        WorldRng::from_seed(stream_seed(world_seed, stable_index))
    }

    /// The next 64 random bits.
    pub fn next_u64(&mut self) -> u64 {
        let [s0, s1, s2, s3] = self.state;
        let result = s0.wrapping_add(s3).rotate_left(23).wrapping_add(s0);
        let shifted = s1 << 17;
        let s2 = s2 ^ s0;
        let s3 = s3 ^ s1;
        let s1 = s1 ^ s2;
        let s0 = s0 ^ s3;
        self.state = [s0, s1, s2 ^ shifted, s3.rotate_left(45)];
        result
    }

    /// The next 32 random bits (the high half of a 64-bit draw, which is the better-mixed half).
    pub fn next_u32(&mut self) -> u32 {
        (self.next_u64() >> 32) as u32
    }

    /// A uniform number in [0, 1).
    pub fn unit_f64(&mut self) -> f64 {
        let bits = self.next_u64() >> (64 - F64_SIGNIFICAND_BITS);
        bits as f64 / (1u64 << F64_SIGNIFICAND_BITS) as f64
    }

    /// A uniform whole number from 0 up to but not including `bound`; 0 when `bound` is 0.
    pub fn below(&mut self, bound: u64) -> u64 {
        if bound == 0 {
            return 0;
        }
        // Lemire's multiply-and-reject method: unbiased, and usually a single draw.
        let rejection_zone = bound.wrapping_neg() % bound;
        loop {
            let wide = u128::from(self.next_u64()) * u128::from(bound);
            if (wide as u64) >= rejection_zone {
                return (wide >> 64) as u64;
            }
        }
    }

    /// A uniform whole number from `low` to `high`, both included.
    pub fn int_in_range(&mut self, low: i64, high: i64) -> Result<i64, CoreError> {
        if low > high {
            return Err(CoreError::EmptyRange { low, high });
        }
        let span = high.abs_diff(low);
        let offset = match span.checked_add(1) {
            Some(count) => self.below(count),
            None => self.next_u64(),
        };
        Ok(low.wrapping_add_unsigned(offset))
    }

    /// True with the given probability; probabilities at or below 0 never happen, at or above 1 always do.
    pub fn chance(&mut self, probability: f64) -> bool {
        self.unit_f64() < probability
    }
}

/// The seed of stream `stable_index` of a world seeded with `world_seed`.
fn stream_seed(world_seed: u64, stable_index: u64) -> u64 {
    let index_mix = splitmix_finalize(stable_index.wrapping_add(SPLITMIX_GAMMA));
    splitmix_finalize(world_seed ^ index_mix)
}

/// SplitMix64: used only to expand a seed into generator state.
struct SplitMix64 {
    state: u64,
}

impl SplitMix64 {
    fn next(&mut self) -> u64 {
        self.state = self.state.wrapping_add(SPLITMIX_GAMMA);
        splitmix_finalize(self.state)
    }
}

/// The SplitMix64 output function (a 64-bit bit mixer).
fn splitmix_finalize(value: u64) -> u64 {
    let z = (value ^ (value >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    let z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splitmix_matches_published_sequence_for_seed_zero() {
        let mut mixer = SplitMix64 { state: 0 };
        assert_eq!(mixer.next(), 0xE220_A839_7B1D_CDAF);
        assert_eq!(mixer.next(), 0x6E78_9E6A_A1B9_65F4);
    }

    #[test]
    fn xoshiro_matches_reference_outputs_for_state_one_to_four() {
        let mut rng = WorldRng {
            state: [1, 2, 3, 4],
        };
        assert_eq!(rng.next_u64(), 41_943_041);
        assert_eq!(rng.next_u64(), 58_720_359);
        assert_eq!(rng.next_u64(), 3_588_806_011_781_223);
    }

    #[test]
    fn same_seed_gives_same_sequence() {
        let mut a = WorldRng::from_seed(42);
        let mut b = WorldRng::from_seed(42);
        assert!((0..1000).all(|_| a.next_u64() == b.next_u64()));
    }

    #[test]
    fn worker_streams_are_reproducible_and_distinct() {
        let first: Vec<u64> = (0..64)
            .map(|i| WorldRng::for_stream(7, i).next_u64())
            .collect();
        let again: Vec<u64> = (0..64)
            .map(|i| WorldRng::for_stream(7, i).next_u64())
            .collect();
        assert_eq!(first, again);
        let mut unique = first.clone();
        unique.sort_unstable();
        unique.dedup();
        assert_eq!(unique.len(), first.len());
        assert_ne!(
            WorldRng::for_stream(7, 0).next_u64(),
            WorldRng::for_stream(8, 0).next_u64()
        );
    }

    #[test]
    fn below_stays_in_range_and_is_roughly_uniform() {
        let mut rng = WorldRng::from_seed(1);
        let mut counts = [0u32; 6];
        for _ in 0..60_000 {
            counts[rng.below(6) as usize] += 1;
        }
        // Each face expects 10,000; 600 is more than six standard deviations (about 91).
        assert!(
            counts.iter().all(|&c| c.abs_diff(10_000) < 600),
            "{counts:?}"
        );
        assert_eq!(rng.below(0), 0);
        assert_eq!(rng.below(1), 0);
    }

    #[test]
    fn int_in_range_includes_both_ends_and_rejects_empty_ranges() {
        let mut rng = WorldRng::from_seed(3);
        let draws: Vec<i64> = (0..2000)
            .map(|_| rng.int_in_range(-2, 2).unwrap())
            .collect();
        assert!(draws.iter().all(|d| (-2..=2).contains(d)));
        assert!(draws.contains(&-2) && draws.contains(&2));
        assert!(rng.int_in_range(i64::MIN, i64::MAX).is_ok());
        assert_eq!(
            rng.int_in_range(5, 4),
            Err(CoreError::EmptyRange { low: 5, high: 4 })
        );
    }

    #[test]
    fn unit_draws_are_in_half_open_interval_with_mean_near_half() {
        let mut rng = WorldRng::from_seed(9);
        let draws: Vec<f64> = (0..100_000).map(|_| rng.unit_f64()).collect();
        assert!(draws.iter().all(|d| (0.0..1.0).contains(d)));
        let mean = draws.iter().sum::<f64>() / draws.len() as f64;
        assert!((mean - 0.5).abs() < 0.005, "{mean}");
    }

    #[test]
    fn chance_respects_certain_and_impossible_probabilities() {
        let mut rng = WorldRng::from_seed(11);
        assert!((0..1000).all(|_| rng.chance(1.0)));
        assert!((0..1000).all(|_| !rng.chance(0.0)));
        let hits = (0..100_000).filter(|_| rng.chance(0.25)).count();
        assert!(hits.abs_diff(25_000) < 1_000, "{hits}");
    }
}
