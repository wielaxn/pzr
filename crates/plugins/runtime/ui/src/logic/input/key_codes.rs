//! The key codes the input rules name (the LWJGL 2 scan code set, spec/ui/input.md, "Key code table").

// TODO: further support?
pub const KEY_ESCAPE: u16 = 1;
pub const KEY_BACKSPACE: u16 = 14;
pub const KEY_TAB: u16 = 15;
pub const KEY_ENTER: u16 = 28;
pub const KEY_LEFT_CONTROL: u16 = 29;
pub const KEY_LEFT_SHIFT: u16 = 42;
pub const KEY_RIGHT_SHIFT: u16 = 54;
pub const KEY_LEFT_ALT: u16 = 56;
pub const KEY_CAPS_LOCK: u16 = 58;
pub const KEY_NUMPAD_ENTER: u16 = 156;
pub const KEY_RIGHT_CONTROL: u16 = 157;
pub const KEY_RIGHT_ALT: u16 = 184;
pub const KEY_LEFT_META: u16 = 219;
pub const KEY_RIGHT_META: u16 = 220;
pub const KEY_HOME: u16 = 199;
pub const KEY_UP: u16 = 200;
pub const KEY_LEFT: u16 = 203;
pub const KEY_RIGHT: u16 = 205;
pub const KEY_END: u16 = 207;
pub const KEY_DOWN: u16 = 208;
pub const KEY_DELETE: u16 = 211;
pub const KEY_A: u16 = 30;
pub const KEY_C: u16 = 46;
pub const KEY_V: u16 = 47;
pub const KEY_X: u16 = 45;
/// The two keys of each modifier.
pub const SHIFT_KEYS: [u16; 2] = [KEY_LEFT_SHIFT, KEY_RIGHT_SHIFT];
pub const CONTROL_KEYS: [u16; 2] = [KEY_LEFT_CONTROL, KEY_RIGHT_CONTROL];
pub const ALT_KEYS: [u16; 2] = [KEY_LEFT_ALT, KEY_RIGHT_ALT];
pub const META_KEYS: [u16; 2] = [KEY_LEFT_META, KEY_RIGHT_META];

/// Whether a key code is one of the function keys (59 to 68, 87 to 105 and 113), which a text box ignores (I25).
pub fn is_function_key(code: u16) -> bool {
	(59..=68).contains(&code) || (87..=105).contains(&code) || code == 113
}
