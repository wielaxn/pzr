//! Whether the server is loading map data.

/// True while the server loads map data; the server's block waits and tries again at the next tick (spec `spec/sim/vision.md`
/// S2). Written by whatever loads the map.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct MapLoading(pub bool);
