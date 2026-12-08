//! The pure rules of the animation plugin.
//!
//! - [`conditions`]: whether the conditions of action transitions and of nodes pass (animation-state AS6, AS11).
//! - [`action_machine`]: one evaluation of the action state machine (AS4, AS5; player-states PS2 to PS6).
//! - [`node_selection`]: which nodes of an animation state play (AS11).
//! - [`blend_field`]: the weights of a node's blend field (AS16).
//! - [`rules`]: the animation's own setting, the idle blend's pinned variant (D312).
//! - [`blend_outline`], [`outline_ties`]: the pick outside every triangle, the outline's order and the draw of its ties (AS39).
//! - [`node_progress`]: how long a node takes to rise and to fall, from the entry it was made through (AS31, AS33).
//! - [`node_speed`]: how fast a node plays (AS15).
//! - [`entry_clip`]: the clip of an entry while its node waits, and the removal of nodes (AS32, AS35).
//! - [`entry_search`]: the entries a node is made through, found when nodes are made (AS30).
//! - [`layer_slots`]: which sub-layer slot plays which child state, and that a slot is kept while its child stays (AS8, AS27).
//! - [`layer_update`]: starting, replacing and fading nodes, and the transitions between them (AS13, AS14).
//! - [`track_clock`]: the time of the tracks, with the sync (AS17, animation-clips AC7).
//! - [`node_events`]: when a node's events fire and what `SetVariable` sets (AS19 to AS21).
//! - [`root_motion`]: the movement the clips give in one update (animation-clips AC15, AC16).
//! - [`turn_flags`]: the turn flags of a moving character and the twist they are made from (AS25).
//! - [`root_bone_weight`]: the weight a sub-layer track has on the root-motion bone (AC12, AC16, AS18).
//! - [`pose_mixing`]: the pose of an actor from its tracks (animation-clips AC9 to AC12, AS18).
//! - [`aim_arms_hold`], [`drawn_pose`]: the drawn pose that keeps the arms of a held aim in the aim pose through a tap of a movement key (Q339).
//! - [`mixed_tracks`]: the named tracks a pose is mixed from, for the log of the bones.
//! - [`torso_twist`], [`maximum_twist`], [`twist_switch`], [`pose_finish`]: the spine twist of a person: its angles, their limit, the switch and
//!   how the pose is finished (animation-clips AC19, AC19a, AC19b, AC20b).
//! - [`aim_variables`]: the aim and strafe variables of a player that aims (PL-A1 to PL-A3, PL-V8).
//! - [`player_variables`]: the animation variables a local player's locomotion sets.
//! - [`traversal`]: the traversal states of the player: their variables, what entering and leaving sets, movement and collision in them
//!   (player-traversal TV16, TV30 to TV37, TV42).

pub mod action_machine;
pub mod aim_arms_hold;
pub mod aim_variables;
pub mod bite_reaction;
pub mod blend_field;
pub mod blend_outline;
pub mod conditions;
pub mod drawn_pose;
pub mod entry_clip;
pub mod entry_search;
pub mod layer_slots;
pub mod layer_update;
pub mod maximum_twist;
pub mod melee_press;
pub mod mixed_tracks;
pub mod node_events;
pub mod node_progress;
pub mod node_selection;
pub mod node_speed;
pub mod outline_ties;
pub mod player_variables;
pub mod pose_finish;
pub mod pose_mixing;
pub mod root_bone_weight;
pub mod root_motion;
pub mod rules;
pub mod swing_objects;
pub mod swing_setup;
pub mod torso_twist;
pub mod track_clock;
pub mod traversal;
pub mod turn_flags;
pub mod twist_switch;
pub mod window_states;
