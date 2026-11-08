//! The backends behind the sound trait: the silent one, the one that logs its calls, and the user's installed FMOD (the platform
//! layer), with the choice of which to open from the settings.

pub mod choice;
pub mod fmod;
pub mod mode;
pub mod recording;
pub mod silent;
