//! The character the stock camera follows.

use crate::types::character_facts::CharacterFacts;

/// The character the stock camera follows; empty while nobody is played (the free viewer camera is used then).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct FollowedCharacter(pub Option<CharacterFacts>);
