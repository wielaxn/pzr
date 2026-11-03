//! The direction the player faces.

use super::SceneError;

/// The eight compass directions of the scene file's `facing`; north is minus y, east is plus x.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Facing {
    North,
    NorthEast,
    East,
    SouthEast,
    South,
    SouthWest,
    West,
    NorthWest,
}

impl Facing {
    /// Reads `N NE E SE S SW W NW`.
    pub fn parse(text: &str) -> Result<Facing, SceneError> {
        Ok(match text {
            "N" => Facing::North,
            "NE" => Facing::NorthEast,
            "E" => Facing::East,
            "SE" => Facing::SouthEast,
            "S" => Facing::South,
            "SW" => Facing::SouthWest,
            "W" => Facing::West,
            "NW" => Facing::NorthWest,
            other => return Err(SceneError::new(format!("unknown facing {other:?}"))),
        })
    }

    /// The scene file's letters for this direction.
    pub fn letters(self) -> &'static str {
        match self {
            Facing::North => "N",
            Facing::NorthEast => "NE",
            Facing::East => "E",
            Facing::SouthEast => "SE",
            Facing::South => "S",
            Facing::SouthWest => "SW",
            Facing::West => "W",
            Facing::NorthWest => "NW",
        }
    }

    /// A unit vector (x, y) in world tiles pointing the way the player looks.
    pub fn direction(self) -> (f64, f64) {
        let diagonal = std::f64::consts::FRAC_1_SQRT_2;
        match self {
            Facing::North => (0.0, -1.0),
            Facing::NorthEast => (diagonal, -diagonal),
            Facing::East => (1.0, 0.0),
            Facing::SouthEast => (diagonal, diagonal),
            Facing::South => (0.0, 1.0),
            Facing::SouthWest => (-diagonal, diagonal),
            Facing::West => (-1.0, 0.0),
            Facing::NorthWest => (-diagonal, -diagonal),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn north_looks_toward_smaller_y_and_east_toward_larger_x() {
        assert_eq!(Facing::North.direction(), (0.0, -1.0));
        assert_eq!(Facing::East.direction(), (1.0, 0.0));
    }

    #[test]
    fn every_set_of_letters_reads_back() {
        for letters in ["N", "NE", "E", "SE", "S", "SW", "W", "NW"] {
            assert_eq!(Facing::parse(letters).unwrap().letters(), letters);
        }
        assert!(Facing::parse("up").is_err());
    }
}
