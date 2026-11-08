//! Declarations of the parts of the LuaJIT C API this crate calls (the Lua 5.1 API). Names and signatures are the
//! public API of Lua 5.1 / LuaJIT 2.1. Every function that can raise a Lua error is declared `C-unwind`.
#![allow(non_camel_case_types)]

use std::ffi::{c_char, c_int, c_void};

/// The interpreter state. Opaque.
#[repr(C)]
pub struct lua_State {
	_private: [u8; 0],
}

pub type lua_CFunction = unsafe extern "C-unwind" fn(*mut lua_State) -> c_int;

pub const LUA_REGISTRYINDEX: c_int = -10000;
pub const LUA_GLOBALSINDEX: c_int = -10002;
pub const LUA_MULTRET: c_int = -1;

pub const LUA_TNONE: c_int = -1;
pub const LUA_TNIL: c_int = 0;
pub const LUA_TBOOLEAN: c_int = 1;
pub const LUA_TLIGHTUSERDATA: c_int = 2;
pub const LUA_TNUMBER: c_int = 3;
pub const LUA_TSTRING: c_int = 4;
pub const LUA_TTABLE: c_int = 5;
pub const LUA_TFUNCTION: c_int = 6;
pub const LUA_TUSERDATA: c_int = 7;

pub const LUA_OK: c_int = 0;
pub const LUA_GCCOLLECT: c_int = 2;
pub const LUA_GCCOUNT: c_int = 3;

pub const LUAJIT_MODE_ENGINE: c_int = 0;
pub const LUAJIT_MODE_OFF: c_int = 0x0000;
pub const LUAJIT_MODE_ON: c_int = 0x0100;

/// Pseudo-index of the `n`th upvalue of the running C function.
pub const fn lua_upvalueindex(n: c_int) -> c_int {
	LUA_GLOBALSINDEX - n
}

unsafe extern "C-unwind" {
	pub fn luaL_newstate() -> *mut lua_State;
	pub fn lua_close(l: *mut lua_State);
	pub fn luaL_openlibs(l: *mut lua_State);
	pub fn lua_gettop(l: *mut lua_State) -> c_int;
	pub fn lua_settop(l: *mut lua_State, idx: c_int);
	pub fn lua_pushvalue(l: *mut lua_State, idx: c_int);
	pub fn lua_remove(l: *mut lua_State, idx: c_int);
	pub fn lua_insert(l: *mut lua_State, idx: c_int);
	pub fn lua_checkstack(l: *mut lua_State, extra: c_int) -> c_int;
	pub fn lua_type(l: *mut lua_State, idx: c_int) -> c_int;
	pub fn lua_toboolean(l: *mut lua_State, idx: c_int) -> c_int;
	pub fn lua_tonumber(l: *mut lua_State, idx: c_int) -> f64;
	pub fn lua_tolstring(l: *mut lua_State, idx: c_int, len: *mut usize) -> *const c_char;
	pub fn lua_objlen(l: *mut lua_State, idx: c_int) -> usize;
	pub fn lua_touserdata(l: *mut lua_State, idx: c_int) -> *mut c_void;
	pub fn lua_rawequal(l: *mut lua_State, a: c_int, b: c_int) -> c_int;
	pub fn lua_pushnil(l: *mut lua_State);
	pub fn lua_pushnumber(l: *mut lua_State, n: f64);
	pub fn lua_pushlstring(l: *mut lua_State, s: *const c_char, len: usize);
	pub fn lua_pushboolean(l: *mut lua_State, b: c_int);
	pub fn lua_pushcclosure(l: *mut lua_State, f: lua_CFunction, upvalues: c_int);
	pub fn lua_createtable(l: *mut lua_State, narr: c_int, nrec: c_int);
	pub fn lua_rawget(l: *mut lua_State, idx: c_int);
	pub fn lua_rawset(l: *mut lua_State, idx: c_int);
	pub fn lua_rawgeti(l: *mut lua_State, idx: c_int, n: c_int);
	pub fn lua_rawseti(l: *mut lua_State, idx: c_int, n: c_int);
	pub fn lua_getfield(l: *mut lua_State, idx: c_int, key: *const c_char);
	pub fn lua_setfield(l: *mut lua_State, idx: c_int, key: *const c_char);
	pub fn lua_setmetatable(l: *mut lua_State, idx: c_int) -> c_int;
	pub fn lua_newuserdata(l: *mut lua_State, size: usize) -> *mut c_void;
	pub fn lua_pcall(l: *mut lua_State, nargs: c_int, nresults: c_int, errfunc: c_int) -> c_int;
	pub fn lua_error(l: *mut lua_State) -> c_int;
	pub fn lua_ishalt(l: *mut lua_State, idx: c_int) -> c_int;
	pub fn lua_halt(l: *mut lua_State) -> !;
	pub fn lua_gc(l: *mut lua_State, what: c_int, data: c_int) -> c_int;
	pub fn luaL_ref(l: *mut lua_State, table: c_int) -> c_int;
	pub fn luaL_unref(l: *mut lua_State, table: c_int, reference: c_int);
	pub fn luaL_loadbuffer(
		l: *mut lua_State,
		buffer: *const c_char,
		len: usize,
		name: *const c_char,
	) -> c_int;
	pub fn luaL_traceback(l: *mut lua_State, l1: *mut lua_State, msg: *const c_char, level: c_int);
	pub fn luaJIT_setmode(l: *mut lua_State, idx: c_int, mode: c_int) -> c_int;
}
