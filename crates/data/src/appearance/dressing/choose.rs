//! Choosing which clothing item a reference gives, and whether it is worn. spec: data.clothing.outfits.001 O3, O4.

use pz_core::rng::WorldRng;

use super::defaults::random_index;
use crate::appearance::outfits::OutfitItemRef;

/// O3: the guid of the candidate a reference picks. A reference with `n` alternatives has `n + 1` candidates
/// (itself and the pick of each alternative), each equally likely; an alternative with alternatives of its own
/// picks among them first. `None` is a reference with no guid.
pub fn pick_candidate<'r>(reference: &'r OutfitItemRef, rng: &mut WorldRng) -> Option<&'r str> {
    let alternatives = &reference.sub_items;
    let Some(choice) = random_index(rng, alternatives.len() + 1) else {
        return reference.guid.as_deref();
    };
    match choice {
        0 => reference.guid.as_deref(),
        n => pick_candidate(&alternatives[n - 1], rng),
    }
}

/// O4: the reference's own chance is met by a draw in [0, 1) that is at most the chance (a chance that is not a
/// number is never met).
pub fn chance_is_met(probability: f64, rng: &mut WorldRng) -> bool {
    rng.unit_f64() <= probability
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reference(guid: &str, subs: Vec<OutfitItemRef>) -> OutfitItemRef {
        OutfitItemRef {
            probability: 1.0,
            guid: Some(guid.to_owned()),
            sub_items: subs,
        }
    }

    fn shares(reference: &OutfitItemRef, draws: usize) -> Vec<(String, usize)> {
        let mut rng = WorldRng::from_seed(5);
        let mut counts = std::collections::BTreeMap::new();
        for _ in 0..draws {
            let guid = pick_candidate(reference, &mut rng).unwrap().to_owned();
            *counts.entry(guid).or_insert(0usize) += 1;
        }
        counts.into_iter().collect()
    }

    #[test]
    fn a_reference_with_alternatives_picks_each_candidate_equally() {
        let item = reference(
            "a",
            vec![
                reference("b", vec![]),
                reference("c", vec![]),
                reference("d", vec![]),
            ],
        );
        for (_, count) in shares(&item, 8000) {
            assert!((1800..2200).contains(&count), "{count}");
        }
    }

    #[test]
    fn a_nested_alternative_picks_among_its_own_first() {
        let item = reference(
            "ref",
            vec![reference(
                "sub",
                vec![reference("leaf1", vec![]), reference("leaf2", vec![])],
            )],
        );
        let counts = shares(&item, 12_000);
        let share = |name: &str| counts.iter().find(|(n, _)| n == name).unwrap().1;
        assert!((5600..6400).contains(&share("ref")));
        for leaf in ["sub", "leaf1", "leaf2"] {
            assert!((1700..2300).contains(&share(leaf)), "{leaf}");
        }
    }

    #[test]
    fn chances_of_one_or_more_always_hold_and_zero_or_not_a_number_never() {
        let mut rng = WorldRng::from_seed(3);
        assert!((0..1000).all(|_| chance_is_met(1.0, &mut rng)));
        assert!((0..1000).all(|_| chance_is_met(3.0, &mut rng)));
        assert!((0..1000).all(|_| !chance_is_met(-1.0, &mut rng)));
        assert!((0..1000).all(|_| !chance_is_met(f64::NAN, &mut rng)));
        let hits = (0..10_000).filter(|_| chance_is_met(0.3, &mut rng)).count();
        assert!((2800..3200).contains(&hits), "{hits}");
    }
}
