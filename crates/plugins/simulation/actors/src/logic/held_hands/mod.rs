//! What the two hands hold, as the variables of the character's animation: the weapon type, the two hand masks and whether a hand can punch
//! (spec held-items HI1, HI5, HI6) and which models they draw (HI8 to HI12).

pub mod hand_masks;
pub mod held_draws;
pub mod hands_held;
pub mod weapon_type;

pub use held_draws::{AttachedDraw, HandDrawState, HeldDraw, HeldShape, attached_draws, held_draws};
pub use hands_held::HandsHeld;
pub use weapon_type::{HeldWeapon, WeaponType};

/// The variable the weapon type is written to.
pub const WEAPON_VARIABLE: &str = "Weapon";
/// The flag that is true for a ranged weapon type (a handgun, a firearm, a thrown item).
pub const RANGED_WEAPON_VARIABLE: &str = "rangedWeapon";
/// The text variable of what the right hand holds, for the arm layer.
pub const RIGHT_HAND_MASK_VARIABLE: &str = "RightHandMask";
/// The text variable of what the left hand holds, for the arm layer.
pub const LEFT_HAND_MASK_VARIABLE: &str = "LeftHandMask";
/// The flag that is true while the primary hand can punch (it holds nothing or a weapon).
pub const CAN_SHOVE_PRIMARY_VARIABLE: &str = "canShoveWPrimary";
/// The flag that is true while the secondary hand can punch.
pub const CAN_SHOVE_SECONDARY_VARIABLE: &str = "canShoveWSecondary";
