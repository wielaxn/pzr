//! What a landed attack of a zombie does to a character's body: the side of the attack, the thresholds of the wound roll, the part hit, the
//! worn defence and the wound itself (spec player-danger DG1 to DG7), as pure functions of a context and a stream of draws.

pub mod after_landing;
pub mod attacked_part;
pub mod bite_mask;
pub mod defence;
pub mod landing;
pub mod side;
pub mod thresholds;
pub mod wound_roll;
