//! The systems of the player, in the order they run; each does one thing.
//!
//! World stage: `demand_squares_around_players` (the squares the player will be tested against are loaded), `add_roof_floors_over_players`
//! (a player over a room adds the roof floors above it).
//! Movement stage, in the order of the spec's update (player-update steps 12 to 16): `player_ground` (what the ground under the place of the previous update takes off the variables) before the actors' `set_speed_variables`, then, after it:
//! `player_input` (keys to a direction and the sneak flag), `player_aim` (the aim input to the aiming flag and the aim's facing), `player_speed_variables` (the factors of the surroundings on the walk and run
//! variables), `player_gait` (walk, run or sprint; walk while aiming), `player_turning` (the facing at once, the body angle after it), `player_strafe_variables`
//! (the variables the strafe clips read), `player_step` (the
//! step the speed makes), `player_collision` (the step against the squares, sliding), `player_vault_start` (a run that a low fence stops becomes a vault), `player_wall_hit` (a sprint into a wall it faces throws the player down), `player_height` (the height on the floor or the stairs, a fall and its landing), `character_separation` (characters pushed apart), `publish_character_state` (the aim, sneak and movement flags the Lua reads).

pub mod add_roof_floors_over_players;
pub mod ask_player_routes;
pub mod character_separation;
pub mod demand_squares_around_players;
pub mod follow_player_routes;
pub mod player_aim;
pub mod player_collision;
pub mod player_gait;
pub mod player_ground;
pub mod player_height;
pub mod player_interact;
pub mod player_input;
pub mod player_speed_variables;
pub mod player_step;
pub mod player_strafe_variables;
pub mod player_turning;
pub mod player_vault_start;
pub mod player_wall_hit;
pub mod publish_character_state;
pub mod release_broken_weapon;
