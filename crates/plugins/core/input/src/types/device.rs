//! Who produced an input.

/// A unique identifier of an input device: the logical keyboard and mouse have fixed ones, a gamepad has its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct DeviceId(pub i32);

/// The logical keyboard.
pub const DEVICE_ID_KEYBOARD: DeviceId = DeviceId(-1);

/// The logical mouse.
pub const DEVICE_ID_MOUSE: DeviceId = DeviceId(-2);
