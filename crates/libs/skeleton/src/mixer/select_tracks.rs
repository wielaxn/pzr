use super::MixTrack;
use super::limits::{MAX_MIXED_TRACKS, MIN_TRACK_WEIGHT};

/// Drops the tracks that do not count and puts the rest in mixing order (spec animation-clips AC11): by layer, inside a layer by
/// priority, inside that by weight, all ascending, so the last track is the one that is mixed first.
///
/// Left out: a track whose weight is below [`MIN_TRACK_WEIGHT`], and a finished track of a layer above 0. When more than
/// [`MAX_MIXED_TRACKS`] remain the spec only says they are dropped as an error; the lowest ones go (the game never gets there).
pub fn select_tracks(tracks: &mut Vec<MixTrack<'_>>) {
	tracks.retain(|t| t.weight >= MIN_TRACK_WEIGHT && !(t.finished && t.layer > 0));
	tracks.sort_by(|a, b| {
		a.layer
			.cmp(&b.layer)
			.then(a.priority.cmp(&b.priority))
			.then(a.weight.total_cmp(&b.weight))
	});
	if tracks.len() > MAX_MIXED_TRACKS {
		let excess = tracks.len() - MAX_MIXED_TRACKS;
		tracks.drain(..excess);
	}
}

/// Scales the weights of the tracks of the first layer so that they add up to 1, with equal shares when all are 0 (spec AC11). The
/// mixer needs this while the character's bones have no pose of the previous update, which is the first frame of a character.
/// `tracks` must already be in mixing order.
pub fn normalise_first_layer(tracks: &mut [MixTrack<'_>]) {
	let Some(first_layer) = tracks.first().map(|t| t.layer) else {
		return;
	};
	let in_layer = tracks.iter().take_while(|t| t.layer == first_layer).count();
	let total: f32 = tracks[..in_layer].iter().map(|t| t.weight).sum();
	for track in &mut tracks[..in_layer] {
		track.weight = if total > 0.0 {
			track.weight / total
		} else {
			1.0 / in_layer as f32
		};
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	fn track(layer: u8, priority: i32, weight: f32) -> MixTrack<'static> {
		MixTrack {
			layer,
			priority,
			weight,
			finished: false,
			bone_weights: None,
			pose: &[],
		}
	}

	#[test]
	fn tracks_are_ordered_by_layer_then_priority_then_weight() {
		let mut tracks = vec![
			track(1, 5, 0.5),
			track(0, 5, 0.9),
			track(0, 7, 0.1),
			track(0, 5, 0.2),
		];
		select_tracks(&mut tracks);
		let order: Vec<_> = tracks
			.iter()
			.map(|t| (t.layer, t.priority, t.weight))
			.collect();
		assert_eq!(order, [(0, 5, 0.2), (0, 5, 0.9), (0, 7, 0.1), (1, 5, 0.5)]);
	}

	#[test]
	fn faint_tracks_and_finished_sub_layer_tracks_are_left_out() {
		let mut finished_root = track(0, 5, 0.5);
		finished_root.finished = true;
		let mut finished_sub = track(2, 5, 0.5);
		finished_sub.finished = true;
		let mut tracks = vec![
			track(0, 5, 0.0005),
			finished_root,
			finished_sub,
			track(3, 5, 0.5),
		];
		select_tracks(&mut tracks);
		assert_eq!(tracks.len(), 2);
		assert_eq!((tracks[0].layer, tracks[1].layer), (0, 3));
	}

	#[test]
	fn the_first_layer_is_scaled_to_one_and_other_layers_are_not() {
		let mut tracks = vec![track(0, 5, 0.2), track(0, 5, 0.3), track(1, 5, 0.4)];
		normalise_first_layer(&mut tracks);
		assert!((tracks[0].weight - 0.4).abs() < 1e-6);
		assert!((tracks[1].weight - 0.6).abs() < 1e-6);
		assert_eq!(tracks[2].weight, 0.4);
	}
}
