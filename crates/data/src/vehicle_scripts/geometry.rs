//! The placed pieces of a vehicle: models, body areas, attachment points, wheels and physics shapes (spec
//! vehicles.md M1, A1, A2, W1, Y1).

use crate::items::read_boolean;
use crate::script::{Block, split_list};

use super::values::{block_id, find_or_add, nested_entries, number, text_or_none, vector};

/// M1: the scale of a model that gives none.
const DEFAULT_MODEL_SCALE: f32 = 1.0;
/// W1: a wheel's radius and width when the script gives none.
const DEFAULT_WHEEL_RADIUS: f32 = 0.5;
const DEFAULT_WHEEL_WIDTH: f32 = 0.4;
/// Y1: a vehicle keeps at most this many physics shapes.
pub const MAX_PHYSICS_SHAPES: usize = 10;
/// Y1: the extents of a mesh shape that gives none.
const UNIT_EXTENTS: [f32; 3] = [1.0; 3];
const IGNORE_VEHICLE_SCALE_KEY: &str = "ignoreVehicleScale";

/// A 3D model of a vehicle or of one of its parts (M1).
#[derive(Debug, Clone, PartialEq)]
pub struct VehicleModel {
    pub id: Option<String>,
    pub file: Option<String>,
    pub scale: f32,
    pub offset: [f32; 3],
    pub rotate: [f32; 3],
    pub attachment_parent: Option<String>,
    pub attachment_self: Option<String>,
    pub ignore_vehicle_scale: bool,
}

impl VehicleModel {
    fn new(id: Option<&str>) -> VehicleModel {
        VehicleModel {
            id: id.map(str::to_owned),
            file: None,
            scale: DEFAULT_MODEL_SCALE,
            offset: [0.0; 3],
            rotate: [0.0; 3],
            attachment_parent: None,
            attachment_self: None,
            ignore_vehicle_scale: false,
        }
    }

    fn apply_block(&mut self, block: &Block<'_>) -> Result<(), String> {
        for (key, value) in nested_entries(block) {
            match key {
                "file" => self.file = text_or_none(value),
                "offset" => self.offset = vector(key, value)?,
                "rotate" => self.rotate = vector(key, value)?,
                "scale" => self.scale = number(key, value)?,
                "attachmentParent" => self.attachment_parent = text_or_none(value),
                "attachmentSelf" => self.attachment_self = text_or_none(value),
                _ if key.eq_ignore_ascii_case(IGNORE_VEHICLE_SCALE_KEY) => {
                    self.ignore_vehicle_scale = read_boolean(value);
                }
                _ => {}
            }
        }
        Ok(())
    }
}

/// M1: a model block merges into the model with its id; models without an id are one model.
pub fn merge_model(models: &mut Vec<VehicleModel>, block: &Block<'_>) -> Result<(), String> {
    let id = block_id(block);
    let existing = models.iter().position(|m| m.id.as_deref() == id);
    let at = existing.unwrap_or_else(|| {
        models.push(VehicleModel::new(id));
        models.len() - 1
    });
    models[at].apply_block(block)
}

/// A body area a mechanic or a passenger refers to (A1).
#[derive(Debug, Clone, PartialEq)]
pub struct Area {
    pub id: Option<String>,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Area {
    /// A1: an area block updates the area with its id.
    pub fn merge(areas: &mut Vec<Area>, block: &Block<'_>) -> Result<(), String> {
        let id = block_id(block);
        let area = find_or_add(
            areas,
            id,
            |a| a.id.as_deref(),
            || Area {
                id: id.map(str::to_owned),
                x: 0.0,
                y: 0.0,
                w: 0.0,
                h: 0.0,
            },
        );
        for (key, value) in nested_entries(block) {
            if key == "xywh" {
                [area.x, area.y, area.w, area.h] = vector(key, value)?;
            }
        }
        Ok(())
    }

    /// V9a: the area scaled by the model scale.
    pub fn scale_by(&mut self, scale: f32) {
        self.x *= scale;
        self.y *= scale;
        self.w *= scale;
        self.h *= scale;
    }
}

/// A point another vehicle or object can attach to (A2).
#[derive(Debug, Clone, PartialEq)]
pub struct Attachment {
    pub id: Option<String>,
    pub bone: Option<String>,
    pub offset: [f32; 3],
    pub rotate: [f32; 3],
    pub can_attach: Option<Vec<String>>,
    pub z_offset: f32,
    pub update_constraint: bool,
}

impl Attachment {
    /// A2: an attachment block updates the attachment with its id.
    pub fn merge(attachments: &mut Vec<Attachment>, block: &Block<'_>) -> Result<(), String> {
        let id = block_id(block);
        let attachment = find_or_add(
            attachments,
            id,
            |a| a.id.as_deref(),
            || Attachment {
                id: id.map(str::to_owned),
                bone: None,
                offset: [0.0; 3],
                rotate: [0.0; 3],
                can_attach: None,
                z_offset: 0.0,
                update_constraint: true,
            },
        );
        for (key, value) in nested_entries(block) {
            match key {
                "bone" => attachment.bone = text_or_none(value),
                "offset" => attachment.offset = vector(key, value)?,
                "rotate" => attachment.rotate = vector(key, value)?,
                "canAttach" => {
                    attachment.can_attach =
                        Some(split_list(value).into_iter().map(str::to_owned).collect());
                }
                "zoffset" => attachment.z_offset = number(key, value)?,
                "updateconstraint" => attachment.update_constraint = read_boolean(value),
                _ => {}
            }
        }
        Ok(())
    }
}

/// A wheel (W1).
#[derive(Debug, Clone, PartialEq)]
pub struct Wheel {
    pub id: Option<String>,
    pub model: Option<String>,
    pub front: bool,
    pub offset: [f32; 3],
    pub radius: f32,
    pub width: f32,
}

impl Wheel {
    fn new(id: Option<&str>) -> Wheel {
        Wheel {
            id: id.map(str::to_owned),
            model: None,
            front: false,
            offset: [0.0; 3],
            radius: DEFAULT_WHEEL_RADIUS,
            width: DEFAULT_WHEEL_WIDTH,
        }
    }

    /// W1: a `wheel` block updates the wheel with its id in the wheel list, else adds one there. A
    /// `crawlThroughWheel` block also updates a wheel of the wheel list, else adds to its own list.
    pub fn merge(
        wheels: &mut Vec<Wheel>,
        crawl_through_wheels: Option<&mut Vec<Wheel>>,
        block: &Block<'_>,
    ) -> Result<(), String> {
        let id = block_id(block);
        let existing = id.and_then(|id| wheels.iter().position(|w| w.id.as_deref() == Some(id)));
        let wheel = match (existing, crawl_through_wheels) {
            (Some(at), _) => &mut wheels[at],
            (None, Some(list)) => {
                list.push(Wheel::new(id));
                list.last_mut().ok_or("wheel list is empty")?
            }
            (None, None) => {
                wheels.push(Wheel::new(id));
                wheels.last_mut().ok_or("wheel list is empty")?
            }
        };
        wheel.apply_block(block)
    }

    fn apply_block(&mut self, block: &Block<'_>) -> Result<(), String> {
        for (key, value) in nested_entries(block) {
            match key {
                "model" => self.model = text_or_none(value),
                "front" => self.front = read_boolean(value),
                "offset" => self.offset = vector(key, value)?,
                "radius" => self.radius = number(key, value)?,
                "width" => self.width = number(key, value)?,
                _ => {}
            }
        }
        Ok(())
    }

    /// V9a: the radius and offset scaled by the model scale.
    pub fn scale_by(&mut self, scale: f32) {
        self.radius *= scale;
        self.offset = self.offset.map(|v| v * scale);
    }
}

/// The three kinds of collision shape (Y1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShapeKind {
    Box,
    Sphere,
    Mesh,
}

impl ShapeKind {
    /// The id a `physics` block must have, exactly in lower case.
    pub fn from_id(id: &str) -> Option<ShapeKind> {
        match id {
            "box" => Some(ShapeKind::Box),
            "sphere" => Some(ShapeKind::Sphere),
            "mesh" => Some(ShapeKind::Mesh),
            _ => None,
        }
    }

    /// The text Lua shows (`getTypeString`).
    pub fn text(self) -> &'static str {
        match self {
            ShapeKind::Box => "box",
            ShapeKind::Sphere => "sphere",
            ShapeKind::Mesh => "mesh",
        }
    }
}

/// A collision shape of the vehicle body (Y1).
#[derive(Debug, Clone, PartialEq)]
pub struct PhysicsShape {
    pub kind: ShapeKind,
    pub offset: [f32; 3],
    pub extents: [f32; 3],
    pub rotate: [f32; 3],
    pub radius: f32,
    pub shape_script: Option<String>,
}

impl PhysicsShape {
    /// Y1: reads a `physics` block; `None` when the shape is dropped (an unknown id, a box with an extent of
    /// 0 or less, a sphere with no radius, a mesh with no shape script).
    pub fn read(block: &Block<'_>) -> Result<Option<PhysicsShape>, String> {
        let Some(kind) = block_id(block).and_then(ShapeKind::from_id) else {
            return Ok(None);
        };
        let mut shape = PhysicsShape {
            kind,
            offset: [0.0; 3],
            extents: [0.0; 3],
            rotate: [0.0; 3],
            radius: 0.0,
            shape_script: None,
        };
        shape.apply_entries(block)?;
        Ok(shape.settle())
    }

    /// The keys of a physics block compare in any case.
    fn apply_entries(&mut self, block: &Block<'_>) -> Result<(), String> {
        for (key, value) in nested_entries(block) {
            match key.to_ascii_lowercase().as_str() {
                "extents" => self.extents = vector(key, value)?,
                "offset" => self.offset = vector(key, value)?,
                "radius" => self.radius = number(key, value)?,
                "rotate" => self.rotate = vector(key, value)?,
                "physicsshapescript" => self.shape_script = text_or_none(value),
                "scale" => self.extents = [number(key, value)?; 3],
                _ => {}
            }
        }
        Ok(())
    }

    /// Y1: drops an unusable shape and gives a mesh without extents the unit extents.
    fn settle(mut self) -> Option<PhysicsShape> {
        match self.kind {
            ShapeKind::Box if self.extents.iter().any(|&e| e <= 0.0) => None,
            ShapeKind::Sphere if self.radius <= 0.0 => None,
            ShapeKind::Mesh if self.shape_script.is_none() => None,
            ShapeKind::Mesh => {
                if self.extents[0] <= 0.0 {
                    self.extents = UNIT_EXTENTS;
                }
                Some(self)
            }
            _ => Some(self),
        }
    }

    /// V9a: the offset and the extents (boxes and meshes) or the radius (spheres) scaled by the model scale.
    pub fn scale_by(&mut self, scale: f32) {
        self.offset = self.offset.map(|v| v * scale);
        if self.kind == ShapeKind::Sphere {
            self.radius *= scale;
        } else {
            self.extents = self.extents.map(|v| v * scale);
        }
    }
}
