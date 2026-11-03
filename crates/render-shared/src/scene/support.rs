//! Scene features the renderer does not honour yet, named in the sidecar's `unsupported` list
//! (docs/dev/tool-formats.md, section 1.3). A feature is never skipped silently.

use super::{PlayerMode, SceneObjectKind, Shot};

use super::shot::{DEBUG_NO_LIGHTING, DEBUG_VISION_POLYGON};
const WEATHER_CLEAR: &str = "clear";
/// Hours at which the light of the stock scenes is that of a clear noon: the light does not follow the clock yet.
const NOON_HOUR: f64 = 12.0;

/// The scene features of a shot that the picture does not show.
pub fn unsupported_features(shot: &Shot) -> Vec<String> {
    let mut missing = Vec::new();
    if shot
        .objects
        .iter()
        .any(|o| matches!(o.kind, SceneObjectKind::Zombie { .. }))
    {
        missing.push("objects: zombie (characters are not drawn)".to_owned());
    }
    if shot
        .objects
        .iter()
        .any(|o| matches!(o.kind, SceneObjectKind::Item { .. }))
    {
        missing.push("objects: item (floor items are not drawn)".to_owned());
    }
    if let Some(unknown) = shot.objects.iter().find_map(|o| match &o.kind {
        SceneObjectKind::Other { kind } => Some(kind),
        _ => None,
    }) {
        missing.push(format!("objects: {unknown}"));
    }
    if shot.settings.player == PlayerMode::Visible {
        missing.push("player: visible (the player is not drawn)".to_owned());
    }
    if shot.settings.weather != WEATHER_CLEAR {
        missing.push(format!("weather: {}", shot.settings.weather));
    }
    if (shot.settings.hour - NOON_HOUR).abs() > f64::EPSILON {
        missing.push("hour: light does not follow the clock".to_owned());
    }
    if !shot.climate.is_empty() {
        missing
            .push("climate: overrides change the camera numbers only, not the picture".to_owned());
    }
    if shot.debug_options.get(DEBUG_VISION_POLYGON) == Some(&true) {
        missing.push(format!("debug_options: {DEBUG_VISION_POLYGON}"));
    }
    missing.extend(
        shot.debug_options
            .keys()
            .filter(|name| {
                name.as_str() != DEBUG_NO_LIGHTING && name.as_str() != DEBUG_VISION_POLYGON
            })
            .map(|name| format!("debug_options: {name}")),
    );
    if shot.vis.is_some() {
        missing.push("vis: the visibility listing is not written yet".to_owned());
    }
    if shot.settings.z < 0 {
        missing.push("z: levels below ground".to_owned());
    }
    missing
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::SceneFile;

    fn missing_for(text: &str) -> Vec<String> {
        unsupported_features(&SceneFile::parse(text, "t").unwrap().shots().remove(0))
    }

    #[test]
    fn a_plain_noon_scene_needs_nothing_unsupported() {
        assert!(
            missing_for(
                r#"{"x": 1, "y": 2, "debug_options": {"FBORenderChunk.NoLighting": true}}"#
            )
            .is_empty()
        );
    }

    #[test]
    fn characters_items_and_a_visible_player_are_named() {
        let text = r#"{"player": "visible", "objects": [
            {"kind": "zombie", "x": 1, "y": 1, "arg": "G"}, {"kind": "item", "x": 1, "y": 1, "arg": "Base.Axe"}]}"#;
        assert_eq!(missing_for(text).len(), 3);
    }

    #[test]
    fn night_and_unknown_debug_options_are_named() {
        let missing = missing_for(r#"{"hour": 0.0, "debug_options": {"Some.Option": true}}"#);
        assert!(missing.iter().any(|m| m.starts_with("hour")));
        assert!(missing.contains(&"debug_options: Some.Option".to_owned()));
    }
}
