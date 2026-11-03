//! The `SpriteOverlayConfig` and `CraftBenchSounds` components (spec entity-components.md C10, C11). Lua cannot see
//! their values; rendering and sound use them.

use crate::items::read_integer;
use crate::script::{Block, nested_entries};

use super::sprite_config::Face;
use super::sprite_config::read_face_for_overlay;

const STYLE_BLOCK: &str = "style";
const PROGRESS_BLOCK: &str = "progress";
const FACE_BLOCK: &str = "face";

/// One overlay style: a style name at a progress, named `<Name>_<N>`.
#[derive(Debug, Clone, PartialEq)]
pub struct OverlayStyle {
    pub name: String,
    pub faces: Vec<Face>,
}

/// C10: overlay styles by growth or drying progress.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SpriteOverlayConfig {
    pub styles: Vec<OverlayStyle>,
}

impl SpriteOverlayConfig {
    /// C10: `style <Name> { progress <N> { face <Id> { layer { row = ... } } } }`. `N` must be an integer. A
    /// duplicate (style, progress) pair keeps the earlier block.
    pub fn apply_block(&mut self, block: &Block<'_>) -> Result<(), String> {
        for style in block.children().filter(|c| c.kind() == STYLE_BLOCK) {
            for progress in style.children().filter(|c| c.kind() == PROGRESS_BLOCK) {
                let number = read_integer(progress.name())
                    .ok_or_else(|| format!("progress {} is not an integer", progress.name()))?;
                let name = format!("{}_{number}", style.name());
                if self.styles.iter().any(|s| s.name == name) {
                    continue;
                }
                let faces = progress
                    .children()
                    .filter(|f| f.kind().eq_ignore_ascii_case(FACE_BLOCK))
                    .filter_map(read_face_for_overlay)
                    .collect();
                self.styles.push(OverlayStyle { name, faces });
            }
        }
        Ok(())
    }

    /// C10: a style is valid when it has a face; the config when all styles are.
    pub fn is_valid(&self) -> bool {
        self.styles.iter().all(|s| !s.faces.is_empty())
    }
}

/// One sound a bench plays: the game sound name and up to three parameters (C11).
#[derive(Debug, Clone, PartialEq)]
pub struct BenchSound {
    pub id: String,
    pub sound: String,
    pub parameters: [Option<String>; 3],
}

/// C11: the sounds of a bench.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CraftBenchSounds {
    pub sounds: Vec<BenchSound>,
}

impl CraftBenchSounds {
    /// C11: each entry `Name = Sound [p1 [p2 [p3]]]` adds a sound; the value is cut at white space. The fourth
    /// piece takes the third piece's text (a bug of the game, kept).
    pub fn apply_block(&mut self, block: &Block<'_>) {
        for (key, value) in nested_entries(block).filter(|(_, value)| !value.is_empty()) {
            let pieces: Vec<&str> = value.split_whitespace().collect();
            let Some(sound) = pieces.first() else {
                continue;
            };
            let piece = |at: usize| pieces.get(at).map(|p| (*p).to_owned());
            let third = piece(3).and_then(|_| piece(2));
            self.sounds.push(BenchSound {
                id: key.to_owned(),
                sound: (*sound).to_owned(),
                parameters: [piece(1), piece(2), third],
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::script::read_generic_block;

    #[test]
    fn bench_sounds_split_the_value_and_the_fourth_piece_repeats_the_third() {
        let block = read_generic_block(
            "component CraftBenchSounds { AddInput = Snd 1 2 3, Running = Loop, }",
        )
        .unwrap();
        let mut sounds = CraftBenchSounds::default();
        sounds.apply_block(&block);
        assert_eq!(
            sounds.sounds[0].parameters,
            [Some("1".into()), Some("2".into()), Some("2".into())]
        );
        assert_eq!(sounds.sounds[1].sound, "Loop");
        assert_eq!(sounds.sounds[1].parameters, [None, None, None]);
    }

    #[test]
    fn overlay_styles_are_named_by_style_and_progress() {
        let block = read_generic_block(
            "component SpriteOverlayConfig { style Wheat { progress 0 { face N { layer { row = a, } } } \
             progress 50 { } progress 0 { } } style default { progress 100 { face S { layer { row = b, } } } } }",
        )
        .unwrap();
        let mut config = SpriteOverlayConfig::default();
        config.apply_block(&block).unwrap();
        let names: Vec<&str> = config.styles.iter().map(|s| s.name.as_str()).collect();
        assert_eq!(names, ["Wheat_0", "Wheat_50", "default_100"]);
        assert!(!config.is_valid());
        let bad =
            read_generic_block("component SpriteOverlayConfig { style W { progress x { } } }")
                .unwrap();
        assert!(SpriteOverlayConfig::default().apply_block(&bad).is_err());
    }
}
