//! The pure rules of the local player's movement.
//!
//! - [`keys`]: the four direction keys to a world direction (PL-I1).
//! - [`path_course`]: the route a walking player follows: the corner points walked one after the other, and when the walk ends (PL-P2 to PL-P6).
//! - [`gait`]: walk, run or sprint from the keys and the character's state (PL-G1 to PL-G4), and the sprint toggle (PL-I4).
//! - [`speed`]: the speed of a gait in squares a second from the speed variables (client-rates G2, G7, I2).
//! - [`startup`]: how the speed climbs after the keys go down and falls after they are released (client-rates G4).
//! - [`fall`]: the fall under constant acceleration, its speed classes and the landing class (player-traversal TF1, TF2).
//! - [`landing_loss`]: the health a landing asks for (TF3 steps 1 to 5).
//! - [`hand_drops`]: when the knee routine of a stumble drops the items of both hands (weapon-equip WE16, TF5).
//! - [`vertical`]: the height for one update: standing, falling and landing, with the stairs' surface (TF1, PL-M4).
//! - [`vault`]: when a run at a fence becomes a vault, how it comes out and the stumble's chance (player-traversal TF7, TF8).
//! - [`window`]: the open-window state's outcome, the struggle at a locked window and the panic of a hammered interact key (WI12).
//! - [`window_slide`]: the steps a window climb makes by itself: easing to the window's middle line and crossing its edge (TV11).
//! - [`variables`]: the factors on the walk and run variables that are not the body's (PL-V4, PL-V5, PL-V9).
//! - [`aiming`]: the facing an aiming player takes (PL-T1, PL-T5).
//! - [`strafe`]: the strafe variable, the move direction in the body's frame and the speed at each angle to the facing (PL-A2, AIM-S6).
//! - [`strafe_ramp`]: how an aiming player without the strafe clips picks up speed and loses it (AIM-S8).
//! - [`turning`]: the body angle turning towards the facing (PL-T1 to PL-T3, PL-T6).
//! - [`shortest_angle`]: the shortest signed angle between two directions in single-precision radians, shared by the body's step and the
//!   animation's turn flags (animation-state AS25a).
//! - [`underfoot`]: the ground at a place for the speed variables: outdoors, natural floor, sand, the climate's wet ground (PL-V2, PL-B6).
//! - [`single_place`]: the place kept in single precision, each update's step added in single precision (PL-M7).
//!
//! The step against the squares, the separation of characters and the sprint fall at a wall are in `pz-collision`.

pub mod aiming;
pub mod fall;
pub mod gait;
pub mod hand_drops;
pub mod interact;
pub mod keys;
pub mod path_course;
pub mod path_walk;
pub mod landing_loss;
pub mod rules;
pub mod shortest_angle;
pub mod single_place;
pub mod speed;
pub mod startup;
pub mod strafe;
pub mod strafe_ramp;
pub mod turning;
pub mod underfoot;
pub mod variables;
pub mod vault;
pub mod vertical;
pub mod window;
pub mod window_slide;
