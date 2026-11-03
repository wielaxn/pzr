//! Things a scene file places: objects, probes, extra tiles and the visibility listing request.

/// What an object of the scene is.
#[derive(Debug, Clone, PartialEq)]
pub enum SceneObjectKind {
    /// One standing zombie of an outfit, at a place inside its square.
    Zombie { outfit: String, at: (f64, f64) },
    /// A floor item, at a place inside its square and a height above the floor.
    Item {
        full_type: String,
        at: (f64, f64),
        height: f64,
    },
    /// A sprite drawn on the square as an extra object.
    Tile { sprite: String },
    /// A kind this reader does not know; kept so the sidecar can name it.
    Other { kind: String },
}

/// One entry of the scene's `objects` list.
#[derive(Debug, Clone, PartialEq)]
pub struct SceneObject {
    pub kind_name: String,
    pub x: i32,
    pub y: i32,
    pub z: i32,
    pub kind: SceneObjectKind,
}

/// One entry of the scene's `probes` list: an extra square for the projection dump.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Probe {
    pub label: String,
    pub x: i32,
    pub y: i32,
    pub z: i32,
}

/// A sprite a phase draws on top of the scene's own tiles, for that phase only.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExtraTile {
    pub x: i32,
    pub y: i32,
    pub z: i32,
    pub sprite: String,
}

/// The scene's `vis` request: list every square within `radius` of the player, on levels `lowest..=highest`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VisRequest {
    pub radius: i32,
    pub lowest_level: i32,
    pub highest_level: i32,
}
