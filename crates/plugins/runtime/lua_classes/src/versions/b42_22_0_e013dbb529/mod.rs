//! The Lua-visible classes, one file per class, in folders after the package of the class: `zombie`, `java`, `fmod`, and `globals` for the
//! holders of global functions. Written by hand; every other name of the install's list is a generated placeholder (`logic`).

#[path = "fmod/mod.rs"]
pub mod fmod;
#[path = "globals/mod.rs"]
pub mod globals;
#[path = "java/mod.rs"]
pub mod java;
#[path = "org/mod.rs"]
pub mod org;
#[path = "zombie/mod.rs"]
pub mod zombie;
