//! The logger: both sets, the ring and the redactor behind one object; the call sites reach it through `global`.

use std::fmt;
use std::io;
use std::time::Instant;

use crate::call_site::CallSite;
use crate::clock::Clock;
use crate::compat::{CompatSink, StockEvent, caller_text, configuration_printout};
use crate::config::{LogConfig, SourceDetail};
use crate::context;
use crate::generation;
use crate::identity::Identity;
use crate::level::Level;
use crate::native::{NativeEvent, NativeSink, SourceFilter, text_line};
use crate::redact::Redactor;
use crate::ring::RingBuffer;
use crate::role::Role;
use crate::set_mask::SetMask;
use crate::stock_category::StockCategory;
use crate::stock_level::StockLevel;
use std::sync::Arc;

/// Both sets, the ring and the secrets list.
#[derive(Debug)]
pub struct Logger {
	role: Role,
	identity: Identity,
	clock: Arc<dyn Clock>,
	compat: Option<CompatSink>,
	native: NativeSink,
	ring: Option<RingBuffer>,
	redactor: Redactor,
	started: Instant,
}

impl Logger {
	/// Opens the files the configuration asks for (rotating the old `Logs/` first). The logger writes nothing until it is installed.
	pub fn start(config: LogConfig) -> io::Result<Logger> {
		std::fs::create_dir_all(&config.cache_dir)?;
		let compat = if config.compat.enabled {
			Some(CompatSink::open(
				config.role,
				&config.cache_dir,
				&config.compat,
				config.clock.clone(),
			)?)
		} else {
			None
		};
		let native = NativeSink::open(
			&config.native,
			&config.cache_dir,
			&config.identity,
			&config.clock,
		)?;
		let ring =
			(config.ring.lines > 0).then(|| RingBuffer::new(config.ring.lines, config.ring.level));
		Ok(Logger {
			role: config.role,
			identity: config.identity,
			clock: config.clock,
			compat,
			native,
			ring,
			redactor: Redactor::default(),
			started: Instant::now(),
		})
	}

	/// A logger with no sets: every call site is off. What runs before `start` is installed.
	pub fn null() -> Logger {
		let identity = Identity {
			engine_version: String::new(),
			git_revision: String::new(),
			dirty: false,
			game_build: String::new(),
			stock_version_line: String::new(),
		};
		let off = crate::config::NativeConfig::default();
		let clock: Arc<dyn Clock> = Arc::new(crate::clock::SystemClock);
		Logger {
			role: Role::Client,
			native: NativeSink::open(&off, std::path::Path::new(""), &identity, &clock)
				.expect("an off sink opens nothing"),
			identity,
			clock,
			compat: None,
			ring: None,
			redactor: Redactor::default(),
			started: Instant::now(),
		}
	}

	/// The compat sink, when that set is on.
	pub fn compat(&self) -> Option<&CompatSink> {
		self.compat.as_ref()
	}

	/// The native sink (it wants nothing when its mode is off).
	pub fn native(&self) -> &NativeSink {
		&self.native
	}

	/// The values that must never be written.
	pub fn redactor(&self) -> &Redactor {
		&self.redactor
	}

	/// The lines of the ring, oldest first; empty when the ring is off.
	pub fn ring_lines(&self) -> Vec<String> {
		self.ring
			.as_ref()
			.map(RingBuffer::snapshot)
			.unwrap_or_default()
	}

	/// Sets the level of a stock category and starts a new generation, so every call site asks again.
	pub fn set_stock_level(&self, category: StockCategory, level: StockLevel) {
		if let Some(compat) = &self.compat {
			compat.levels().set(category, level);
			generation::advance();
		}
	}

	/// Replaces the native filter and starts a new generation.
	pub fn set_native_filter(&self, filter: Box<dyn SourceFilter>) {
		self.native.set_filter(filter);
		generation::advance();
	}

	/// Which outputs want a call at this site. Called once per site and generation.
	pub fn decide(&self, site: &CallSite) -> SetMask {
		let source = site.source();
		let mut mask = SetMask::NONE;
		let stock = source.category.stock();
		let compat_wants = match (&self.compat, stock) {
			(Some(compat), Some(stock)) => compat.wants(stock, source.level.stock()),
			_ => false,
		};
		if compat_wants {
			mask = mask.with(SetMask::COMPAT);
		}
		if self.native.wants(site) {
			mask = mask.with(SetMask::NATIVE);
		}
		if self
			.ring
			.as_ref()
			.is_some_and(|ring| source.level.passes(ring.level()))
		{
			mask = mask.with(SetMask::RING);
		}
		mask
	}

	/// Writes one call to the outputs in `mask`. The message is formatted once, here, and only because some output wants it.
	pub fn log_site(&self, site: &CallSite, mask: SetMask, args: fmt::Arguments<'_>) {
		let mut text = String::new();
		let _ = fmt::write(&mut text, args);
		let text = self.redactor.apply(&text);
		if mask.has(SetMask::COMPAT) {
			self.write_compat(site, &text);
		}
		if mask.has(SetMask::NATIVE) || mask.has(SetMask::RING) {
			self.write_native_and_ring(site, mask, &text);
		}
	}

	fn write_compat(&self, site: &CallSite, text: &str) {
		let (Some(compat), Some(stock)) = (&self.compat, site.source().category.stock()) else {
			return;
		};
		let level = site.source().level;
		let caller = (level != Level::Info).then(|| {
			let facts = site.facts();
			caller_text(site.source().module_path, &facts.type_name, &facts.function)
		});
		compat.write(&StockEvent {
			category: stock,
			level: level.stock(),
			caller: caller.as_deref(),
			text,
		});
	}

	fn write_native_and_ring(&self, site: &CallSite, mask: SetMask, text: &str) {
		let source = site.source();
		let facts = site.facts();
		let event = NativeEvent {
			level: source.level,
			category: source.category.name(),
			stock_category: source.category.stock().map(StockCategory::name),
			module_path: source.module_path,
			file: source.file,
			line: source.line,
			function: &facts.function,
			type_name: &facts.type_name,
			trait_name: &facts.trait_name,
			message: text,
			tick: context::tick(),
			frame: context::frame(),
			elapsed_ms: self.started.elapsed().as_millis() as u64,
		};
		if mask.has(SetMask::NATIVE) {
			self.native.write(&event);
		}
		if let (true, Some(ring)) = (mask.has(SetMask::RING), &self.ring) {
			ring.push(text_line(&event, SourceDetail::Full));
		}
	}

	/// Writes a line to the compat set directly (a banner line, a Lua `print`); the category's level still decides.
	pub fn emit_stock(&self, event: &StockEvent<'_>) {
		if let Some(compat) = &self.compat {
			let text = self.redactor.apply(event.text);
			compat.write(&StockEvent {
				text: &text,
				..*event
			});
		}
	}

	/// Writes a line to the native set directly (a Lua line with its own source facts).
	pub fn emit_native(&self, event: &NativeEvent<'_>) {
		if self.native.mode() != crate::config::NativeMode::Off {
			let message = self.redactor.apply(event.message);
			self.native.write(&NativeEvent {
				message: &message,
				..*event
			});
		}
	}

	/// Writes the stock's version line unchanged and, directly after it, the identity line (spec LG33, extension D240).
	pub fn write_version_and_identity(&self) {
		let general = StockCategory::by_name("General").expect("General is a stock category");
		for text in [
			self.identity.stock_version_line.as_str(),
			&self.identity.banner_line(),
		] {
			self.emit_stock(&StockEvent {
				category: general,
				level: StockLevel::General,
				caller: None,
				text,
			});
		}
	}

	/// Writes the levels in force, at General (spec LG10).
	pub fn write_configuration_printout(&self) {
		let Some(compat) = &self.compat else { return };
		let general = StockCategory::by_name("General").expect("General is a stock category");
		for text in configuration_printout(compat.levels()) {
			self.emit_stock(&StockEvent {
				category: general,
				level: StockLevel::General,
				caller: None,
				text: &text,
			});
		}
	}

	/// What kind of process this is.
	pub fn role(&self) -> Role {
		self.role
	}

	/// The clock the logger reads.
	pub fn clock(&self) -> &dyn Clock {
		self.clock.as_ref()
	}
}
