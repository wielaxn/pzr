//! The platform layer: the UDP sockets, the recorded world a replay server serves, and the JSON the harnesses read. Everything else in the plugin is a state machine
//! or a system that never sees a socket or a file.

pub mod host_files;
pub mod json_report;
pub mod replay_content;
pub mod socket;
pub mod udp_client;
