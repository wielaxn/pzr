//! The client's state machine: the screens a frame can be on (the menu, the queue, loading, the game) and how a frame runs on each, in the order of
//! spec/ui/boot-and-flow.md B7 to B26.

mod build;
mod climate_events;
mod context;
mod game_screen;
mod local_player;
mod load_events;
mod loading_draw;
mod loading_screen;
mod loading_step;
mod machine;
mod moodle_feed;
mod new_character;
mod save;
mod screen;
mod title_background;
mod title_video;

pub use context::FlowContext;
pub use loading_screen::LoadingScreen;
pub use machine::{Machine, ProcessExit};
pub use new_character::make_new_character;
pub use screen::Screen;
pub use title_background::TitleBackground;
