//! The four kinds of record a ragdoll definition adds to the physics lists, and how each route reads its entries
//! (spec ragdolls.md F1, G5 to G9).

use super::values::{boolean, float, int, vector3};

/// G5: which list a ragdoll block feeds, decided by its name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Route {
    Constraint,
    Anchor,
    BodyPartInfo,
    BodyDynamics,
}

/// G5: plain text search of the name, case sensitive, in this order, first match wins. A name with none of them
/// reads nothing.
pub fn route_of(name: &str) -> Option<Route> {
    const ROUTES: [(&str, Route); 4] = [
        ("_constraint", Route::Constraint),
        ("_anchor", Route::Anchor),
        ("_bodypartinfo", Route::BodyPartInfo),
        ("_bodydynamics", Route::BodyDynamics),
    ];
    ROUTES
        .iter()
        .find(|(text, _)| name.contains(text))
        .map(|(_, route)| *route)
}

/// A joint between two body parts (G9).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct ConstraintRecord {
    pub joint: i32,
    pub constraint_type: i32,
    pub part_a: i32,
    pub part_b: i32,
    pub axis_a: [f32; 3],
    pub axis_b: [f32; 3],
    pub position_offset_a: [f32; 3],
    pub position_offset_b: [f32; 3],
    pub limit: [f32; 3],
    pub limit_extended: [f32; 3],
}

/// A bone fixed to a body part (G9). `enabled` is the block's own entry: absent means false.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct AnchorRecord {
    pub bone: i32,
    pub body_part: i32,
    pub reverse: bool,
    pub original: bool,
    pub enabled: bool,
}

/// The shape and mass of a body part (G9).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct BodyPartInfoRecord {
    pub part: i32,
    pub calculate_length: bool,
    pub radius: f32,
    pub height: f32,
    pub gap: f32,
    pub shape: i32,
    pub mass: f32,
    pub offset: [f32; 3],
}

/// The damping and friction of a body part (G9).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct BodyDynamicsRecord {
    pub part: i32,
    pub linear_damping: f32,
    pub angular_damping: f32,
    pub deactivation_time: f32,
    pub linear_sleeping_threshold: f32,
    pub angular_sleeping_threshold: f32,
    pub friction: f32,
    pub rolling_friction: f32,
}

/// What one successfully read definition adds, to the list of its route.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Record {
    Constraint(ConstraintRecord),
    Anchor(AnchorRecord),
    BodyPartInfo(BodyPartInfoRecord),
    BodyDynamics(BodyDynamicsRecord),
}

impl Record {
    /// G8: a record with every value at zero, false or the zero vector.
    pub fn empty(route: Route) -> Record {
        match route {
            Route::Constraint => Record::Constraint(ConstraintRecord::default()),
            Route::Anchor => Record::Anchor(AnchorRecord::default()),
            Route::BodyPartInfo => Record::BodyPartInfo(BodyPartInfoRecord::default()),
            Route::BodyDynamics => Record::BodyDynamics(BodyDynamicsRecord::default()),
        }
    }

    /// G6: sets the field named `key` (compared exactly) from the value; keys of other routes are ignored. A
    /// value that cannot be read as the key's type fails the script.
    pub fn apply(&mut self, key: &str, value: &str) -> Result<(), String> {
        match self {
            Record::Constraint(r) => r.apply(key, value),
            Record::Anchor(r) => r.apply(key, value),
            Record::BodyPartInfo(r) => r.apply(key, value),
            Record::BodyDynamics(r) => r.apply(key, value),
        }
    }
}

impl ConstraintRecord {
    fn apply(&mut self, key: &str, value: &str) -> Result<(), String> {
        match key {
            "joint" => self.joint = int(key, value)?,
            "constraintType" => self.constraint_type = int(key, value)?,
            "constraintPartA" => self.part_a = int(key, value)?,
            "constraintPartB" => self.part_b = int(key, value)?,
            "constraintAxisA" => self.axis_a = vector3(key, value)?,
            "constraintAxisB" => self.axis_b = vector3(key, value)?,
            "constraintPositionOffsetA" => self.position_offset_a = vector3(key, value)?,
            "constraintPositionOffsetB" => self.position_offset_b = vector3(key, value)?,
            "constraintLimit" => self.limit = vector3(key, value)?,
            "constraintLimitExtended" => self.limit_extended = vector3(key, value)?,
            _ => {}
        }
        Ok(())
    }
}

impl AnchorRecord {
    fn apply(&mut self, key: &str, value: &str) -> Result<(), String> {
        match key {
            "bone" => self.bone = int(key, value)?,
            "bodyPart" => self.body_part = int(key, value)?,
            "reverse" => self.reverse = boolean(value),
            "original" => self.original = boolean(value),
            "enabled" => self.enabled = boolean(value),
            _ => {}
        }
        Ok(())
    }
}

impl BodyPartInfoRecord {
    fn apply(&mut self, key: &str, value: &str) -> Result<(), String> {
        match key {
            "part" => self.part = int(key, value)?,
            "calculateLength" => self.calculate_length = boolean(value),
            "radius" => self.radius = float(key, value)?,
            "height" => self.height = float(key, value)?,
            "gap" => self.gap = float(key, value)?,
            "shape" => self.shape = int(key, value)?,
            "mass" => self.mass = float(key, value)?,
            "offset" => self.offset = vector3(key, value)?,
            _ => {}
        }
        Ok(())
    }
}

impl BodyDynamicsRecord {
    fn apply(&mut self, key: &str, value: &str) -> Result<(), String> {
        match key {
            "part" => self.part = int(key, value)?,
            "linearDamping" => self.linear_damping = float(key, value)?,
            "angularDamping" => self.angular_damping = float(key, value)?,
            "deactivationTime" => self.deactivation_time = float(key, value)?,
            "linearSleepingThreshold" => self.linear_sleeping_threshold = float(key, value)?,
            "angularSleepingThreshold" => self.angular_sleeping_threshold = float(key, value)?,
            "friction" => self.friction = float(key, value)?,
            "rollingFriction" => self.rolling_friction = float(key, value)?,
            _ => {}
        }
        Ok(())
    }
}
