//! Boots the shipped Lua of the install on the calling thread and hands its event registry to the Lua plugin.
//!
//! The VM belongs to the thread that made it, so the [`LuaHost`] must live as long as the loop that ticks the app, on the same thread.

use std::path::Path;

use crate::ecs::lua_thread::{clear_registry, install_registry};
use crate::logic::boot::{
	BootReport, StartOptions, boot_dedicated_server_then, start_dedicated_server,
};
use crate::logic::host::{HostApi, HostRole};
use crate::logic::install::install_surface_with;
use crate::logic::surface::SurfaceList;
use pz_core::local_config::repo_root;
use pz_lua::{Lua, LuaOptions};

/// The list of the Lua-visible API, written by `tools/gen_lua_api` and never committed.
pub const DEFAULT_SURFACE_LIST: &str = ".local/lua-api/surface.txt";

/// A booted VM. Dropping it removes the registry from the thread.
pub struct LuaHost {
	_lua: Lua,
	report: BootReport,
}

impl LuaHost {
	/// Installs the API, runs the library file, the shared and server Lua of `install`, starts the server and registers the events.
	/// Errors in the Lua files are counted in the report, never fatal; a missing install is.
	pub fn boot(
		install: &Path,
		surface_list: Option<&Path>,
	) -> Result<LuaHost, String> {
		let list =
			surface_list.map_or_else(|| repo_root().join(DEFAULT_SURFACE_LIST), Path::to_path_buf);
		let surface = SurfaceList::read_file_or_empty(&list).map_err(|why| why.to_string())?;
		if surface.classes.is_empty() {
			eprintln!("lua: no surface list at {}; the VM gets no API", list.display());
		}
		let lua = Lua::new(LuaOptions::default()).map_err(|why| why.to_string())?;
		let host = HostApi::new(HostRole::DedicatedServer);
		install_surface_with(&lua, &surface, &host.classes()).map_err(|why| why.to_string())?;
		host.install_globals(&lua).map_err(|why| why.to_string())?;
		let events = host.event_registry().ok_or("the host API is not installed")?;
		let report = boot_dedicated_server_then(&lua, install, |lua, report| {
			start_dedicated_server(
				lua,
				install,
				&surface,
				&events,
				&StartOptions::default(),
				report,
			)
		})
		.map_err(|why| why.to_string())?;
		install_registry(events);
		Ok(LuaHost {
			_lua: lua,
			report,
		})
	}

	/// The boot report: the files run, the errors counted.
	pub fn report(&self) -> &BootReport {
		&self.report
	}
}

impl Drop for LuaHost {
	fn drop(&mut self) {
		clear_registry();
	}
}
