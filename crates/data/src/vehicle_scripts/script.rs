//! The settings of one vehicle script and of the template scripts that share its shape (spec vehicles.md V8 and
//! the block rules). Reading is in `top_level.rs` and `blocks.rs`, finishing in `finish.rs`.

use crate::script::{Identity, ScriptObject, ScriptSwitches};

use super::geometry::{Area, Attachment, PhysicsShape, VehicleModel, Wheel};
use super::part::VehiclePart;
use super::passenger::Passenger;

/// V8 defaults of the top level keys.
const DEFAULT_MASS: f32 = 800.0;
const DEFAULT_ENGINE_FORCE: f32 = 3000.0;
const DEFAULT_ENGINE_IDLE_SPEED: f32 = 750.0;
const DEFAULT_ROLL_INFLUENCE: f32 = 0.1;
const DEFAULT_STEERING_INCREMENT: f32 = 0.04;
const DEFAULT_STEERING_CLAMP: f32 = 0.4;
const DEFAULT_SUSPENSION_STIFFNESS: f32 = 20.0;
const DEFAULT_SUSPENSION_DAMPING: f32 = 2.3;
const DEFAULT_SUSPENSION_COMPRESSION: f32 = 4.4;
const DEFAULT_SUSPENSION_REST_LENGTH: f32 = 0.6;
const DEFAULT_MAX_SUSPENSION_TRAVEL_CM: f32 = 500.0;
const DEFAULT_WHEEL_FRICTION: f32 = 800.0;
const DEFAULT_OFFROAD_EFFICIENCY: f32 = 1.0;
const DEFAULT_MAX_SPEED: f32 = 20.0;
const DEFAULT_GEAR_RATIO_COUNT: i32 = 4;
const DEFAULT_DURABILITY: i32 = 100;
const DEFAULT_SEATS: i32 = 2;
const DEFAULT_SPECIAL_LOOT_CHANCE: i32 = 8;
const DEFAULT_ENGINE_RPM_TYPE: &str = "jeep";
const DEFAULT_EXTENTS: [f32; 3] = [0.75, 0.5, 2.0];
const DEFAULT_EXTENTS_OFFSET: [f32; 2] = [0.5, 0.5];
/// V8: `forcedColor` when not given: no colour is forced.
const NOT_FORCED: f32 = -1.0;
/// What a script that was never named shows for its module (V21: `Base.null`).
const TEMPLATE_MODULE: &str = "Base";
const UNNAMED: &str = "null";

/// A vehicle script, or the script a vehicle template holds.
#[derive(Debug, Clone, PartialEq)]
pub struct VehicleScript {
    pub identity: Identity,
    pub switches: ScriptSwitches,
    pub mass: f32,
    pub engine_force: f32,
    pub engine_idle_speed: f32,
    pub roll_influence: f32,
    pub steering_increment: f32,
    pub steering_clamp: f32,
    pub suspension_stiffness: f32,
    pub suspension_damping: f32,
    pub suspension_compression: f32,
    pub suspension_rest_length: f32,
    pub max_suspension_travel_cm: f32,
    pub wheel_friction: f32,
    pub animal_trailer_size: f32,
    pub offroad_efficiency: f32,
    pub max_speed: f32,
    pub player_damage_protection: f32,
    pub gear_ratio_count: i32,
    pub front_end_health: i32,
    pub rear_end_health: i32,
    pub storage_capacity: i32,
    pub engine_loudness: i32,
    pub engine_quality: i32,
    pub seats: i32,
    pub mechanic_type: i32,
    pub engine_repair_level: i32,
    pub special_loot_chance: i32,
    pub special_key_ring_chance: i32,
    pub has_siren: bool,
    pub not_kill_crops: bool,
    pub never_spawn_key: bool,
    pub has_lighter: bool,
    pub use_chassis_physics_collision: bool,
    pub engine_rpm_type: String,
    pub car_mechanics_overlay: Option<String>,
    pub car_model_name: Option<String>,
    pub extents: [f32; 3],
    pub center_of_mass_offset: [f32; 3],
    pub physics_chassis_shape: [f32; 3],
    /// V9a: `None` until finishing when the script gave none; finishing derives them.
    pub shadow_extents: Option<[f32; 2]>,
    pub shadow_offset: Option<[f32; 2]>,
    pub extents_offset: [f32; 2],
    /// Hue, saturation and value; -1 means not forced.
    pub forced_color: [f32; 3],
    pub zombie_types: Option<Vec<String>>,
    pub special_key_ring: Option<Vec<String>>,
    pub models: Vec<VehicleModel>,
    pub areas: Vec<Area>,
    pub attachments: Vec<Attachment>,
    pub wheels: Vec<Wheel>,
    pub crawl_through_wheels: Vec<Wheel>,
    pub passengers: Vec<Passenger>,
    pub parts: Vec<VehiclePart>,
    pub physics_shapes: Vec<PhysicsShape>,
    /// The texture of each skin that has one.
    pub skins: Vec<String>,
    /// V10: set by finishing.
    pub crawl_offsets: Vec<f32>,
}

impl ScriptObject for VehicleScript {
    fn identity(&self) -> &Identity {
        &self.identity
    }
    fn identity_mut(&mut self) -> &mut Identity {
        &mut self.identity
    }
    fn switches(&self) -> ScriptSwitches {
        self.switches
    }
}

impl VehicleScript {
    /// A script no entry was applied to. A vehicle has its module and name; a template's script has none
    /// (V21), which Lua shows as `Base.null`.
    pub fn new(module: &str, name: &str) -> VehicleScript {
        VehicleScript {
            identity: Identity::new(module, name),
            switches: ScriptSwitches::default(),
            mass: DEFAULT_MASS,
            engine_force: DEFAULT_ENGINE_FORCE,
            engine_idle_speed: DEFAULT_ENGINE_IDLE_SPEED,
            roll_influence: DEFAULT_ROLL_INFLUENCE,
            steering_increment: DEFAULT_STEERING_INCREMENT,
            steering_clamp: DEFAULT_STEERING_CLAMP,
            suspension_stiffness: DEFAULT_SUSPENSION_STIFFNESS,
            suspension_damping: DEFAULT_SUSPENSION_DAMPING,
            suspension_compression: DEFAULT_SUSPENSION_COMPRESSION,
            suspension_rest_length: DEFAULT_SUSPENSION_REST_LENGTH,
            max_suspension_travel_cm: DEFAULT_MAX_SUSPENSION_TRAVEL_CM,
            wheel_friction: DEFAULT_WHEEL_FRICTION,
            animal_trailer_size: 0.0,
            offroad_efficiency: DEFAULT_OFFROAD_EFFICIENCY,
            max_speed: DEFAULT_MAX_SPEED,
            player_damage_protection: 0.0,
            gear_ratio_count: DEFAULT_GEAR_RATIO_COUNT,
            front_end_health: DEFAULT_DURABILITY,
            rear_end_health: DEFAULT_DURABILITY,
            storage_capacity: DEFAULT_DURABILITY,
            engine_loudness: DEFAULT_DURABILITY,
            engine_quality: DEFAULT_DURABILITY,
            seats: DEFAULT_SEATS,
            mechanic_type: 0,
            engine_repair_level: 0,
            special_loot_chance: DEFAULT_SPECIAL_LOOT_CHANCE,
            special_key_ring_chance: 0,
            has_siren: false,
            not_kill_crops: false,
            never_spawn_key: false,
            has_lighter: true,
            use_chassis_physics_collision: true,
            engine_rpm_type: DEFAULT_ENGINE_RPM_TYPE.to_owned(),
            car_mechanics_overlay: None,
            car_model_name: None,
            extents: DEFAULT_EXTENTS,
            center_of_mass_offset: [0.0; 3],
            physics_chassis_shape: [0.0; 3],
            shadow_extents: None,
            shadow_offset: None,
            extents_offset: DEFAULT_EXTENTS_OFFSET,
            forced_color: [NOT_FORCED; 3],
            zombie_types: None,
            special_key_ring: None,
            models: Vec::new(),
            areas: Vec::new(),
            attachments: Vec::new(),
            wheels: Vec::new(),
            crawl_through_wheels: Vec::new(),
            passengers: Vec::new(),
            parts: Vec::new(),
            physics_shapes: Vec::new(),
            skins: Vec::new(),
            crawl_offsets: Vec::new(),
        }
    }

    /// The script of a template: no name, so its full name is `Base.null` (V21).
    pub fn unnamed() -> VehicleScript {
        VehicleScript::new(TEMPLATE_MODULE, UNNAMED)
    }

    /// V9: the scale of the first model (1 without a model).
    pub fn model_scale(&self) -> f32 {
        self.models.first().map_or(1.0, |model| model.scale)
    }

    /// Lua `getSpecialKeyRingChance` reads 0 while there is no key ring list (V8).
    pub fn visible_special_key_ring_chance(&self) -> i32 {
        if self.has_special_key_ring() {
            self.special_key_ring_chance
        } else {
            0
        }
    }

    /// `hasSpecialKeyRing`.
    pub fn has_special_key_ring(&self) -> bool {
        self.special_key_ring
            .as_ref()
            .is_some_and(|list| !list.is_empty())
    }

    /// `hasPhysicsChassisShape`: the chassis vector's squared length is above 0.
    pub fn has_physics_chassis_shape(&self) -> bool {
        let [x, y, z] = self.physics_chassis_shape;
        x * x + y * y + z * z > 0.0
    }

    /// V33: `getSteeringClamp(speed)`, in 32-bit numbers, with the fixed largest clamp 0.9.
    pub fn steering_clamp_at(&self, speed: f32) -> f32 {
        const LARGEST_CLAMP: f32 = 0.9;
        let share = 1.0 - (speed.abs() / self.max_speed).min(1.0);
        (LARGEST_CLAMP - self.steering_clamp) * share + self.steering_clamp
    }

    /// T4: the index of the wheel with this id in the wheel list, -1 when there is none.
    pub fn wheel_index(&self, id: &str) -> i32 {
        self.wheels
            .iter()
            .position(|w| w.id.as_deref() == Some(id))
            .map_or(-1, |at| at as i32)
    }

    /// T4: the part whose id the given part's `parent` names.
    pub fn parent_of(&self, part: &VehiclePart) -> Option<&VehiclePart> {
        let parent_id = part.parent.as_deref()?;
        self.parts
            .iter()
            .find(|p| p.id.as_deref() == Some(parent_id))
    }

    /// T4: how many parts name this part as their parent.
    pub fn child_count(&self, part: &VehiclePart) -> usize {
        let Some(id) = part.id.as_deref() else {
            return 0;
        };
        self.parts
            .iter()
            .filter(|p| p.parent.as_deref() == Some(id))
            .count()
    }

    /// T4: the part is a seat when its container named a passenger that exists.
    pub fn is_seat(&self, part: &VehiclePart) -> bool {
        part.container.as_ref().is_some_and(|c| c.seat_index >= 0)
    }
}
