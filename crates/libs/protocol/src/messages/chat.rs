//! Chat set-up and messages (spec packets-second-set H1 to H4).

use crate::error::{ProtocolError, Result};
use crate::fields::Flag;
use crate::reader::Reader;
use crate::writer::Writer;

/// Chat type of a private chat between two players; the member names follow the settings.
pub const CHAT_TYPE_WHISPER: i32 = 1;

/// One chat tab: its id and the translation key of its title.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChatTabInfo {
	/// Tab id.
	pub id: u16,
	/// Title key.
	pub title: String,
}

/// The chat tabs a client starts with (id 269, server to client), spec H1.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChatInit {
	/// The tabs.
	pub tabs: Vec<ChatTabInfo>,
}

impl ChatInit {
	/// Reads the tab list.
	pub fn read(r: &mut Reader) -> Result<Self> {
		let count = r.count_i16()?;
		let tabs = r.list(count, |r| {
			Ok(ChatTabInfo {
				id: r.u16()?,
				title: r.string()?,
			})
		})?;
		Ok(Self { tabs })
	}

	/// Writes the tab list.
	pub fn write(&self, w: &mut Writer) {
		w.count_i16(self.tabs.len(), "chat tabs");
		for tab in &self.tabs {
			w.u16(tab.id);
			w.string(&tab.title);
		}
	}
}

/// How a chat looks and how far it carries.
#[derive(Debug, Clone, PartialEq)]
pub struct ChatSettings {
	/// Whether the chat is unique.
	pub unique: Flag,
	/// Text colour red, green, blue, alpha.
	pub text_color: [f32; 4],
	/// Font name.
	pub font: String,
	/// Bold text.
	pub bold: Flag,
	/// Images allowed.
	pub images: Flag,
	/// Chat icons shown.
	pub chat_icons: Flag,
	/// Colours allowed.
	pub colors: Flag,
	/// Fonts allowed.
	pub fonts: Flag,
	/// Markup allowed.
	pub bbcode: Flag,
	/// Equal line heights.
	pub equal_line_heights: Flag,
	/// Author shown.
	pub show_author: Flag,
	/// Timestamp shown.
	pub show_timestamp: Flag,
	/// Title shown.
	pub show_title: Flag,
	/// Range in tiles, -1 for no limit.
	pub range: f32,
	/// Range at which zombies hear it, when it has one.
	pub zombie_range: Option<f32>,
}

impl ChatSettings {
	fn read(r: &mut Reader) -> Result<Self> {
		let unique = r.flag()?;
		let text_color = [r.f32()?, r.f32()?, r.f32()?, r.f32()?];
		let font = r.string()?;
		let bold = r.flag()?;
		let images = r.flag()?;
		let chat_icons = r.flag()?;
		let colors = r.flag()?;
		let fonts = r.flag()?;
		let bbcode = r.flag()?;
		let equal_line_heights = r.flag()?;
		let show_author = r.flag()?;
		let show_timestamp = r.flag()?;
		let show_title = r.flag()?;
		let range = r.f32()?;
		let zombie_range = if r.strict_flag("chat zombie range flag")? {
			Some(r.f32()?)
		} else {
			None
		};
		Ok(Self {
			unique,
			text_color,
			font,
			bold,
			images,
			chat_icons,
			colors,
			fonts,
			bbcode,
			equal_line_heights,
			show_author,
			show_timestamp,
			show_title,
			range,
			zombie_range,
		})
	}

	fn write(&self, w: &mut Writer) {
		w.flag(self.unique);
		for value in self.text_color {
			w.f32(value);
		}
		w.string(&self.font);
		for flag in [
			self.bold,
			self.images,
			self.chat_icons,
			self.colors,
			self.fonts,
			self.bbcode,
			self.equal_line_heights,
			self.show_author,
			self.show_timestamp,
			self.show_title,
		] {
			w.flag(flag);
		}
		w.f32(self.range);
		w.strict_flag(self.zombie_range.is_some());
		if let Some(range) = self.zombie_range {
			w.f32(range);
		}
	}
}

/// The two members of a whisper chat.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WhisperMembers {
	/// First member's name.
	pub first: String,
	/// Second member's name.
	pub second: String,
}

/// A player joins a chat (id 270, server to client), spec H1.
#[derive(Debug, Clone, PartialEq)]
pub struct ChatJoin {
	/// 0 general, 1 whisper, 2 say, 3 shout, 4 faction, 5 safehouse, 6 radio, 7 admin, 8 server.
	pub chat_type: i32,
	/// The tab it shows in.
	pub tab: u16,
	/// Chat id; a client must use the id from its own join packet.
	pub chat: i32,
	/// Custom settings, when the chat has them.
	pub settings: Option<ChatSettings>,
	/// Member names, present exactly for a whisper chat.
	pub members: Option<WhisperMembers>,
}

impl ChatJoin {
	/// Reads the join.
	pub fn read(r: &mut Reader) -> Result<Self> {
		let chat_type = r.i32()?;
		let tab = r.u16()?;
		let chat = r.i32()?;
		let settings = if r.strict_flag("chat custom settings flag")? {
			Some(ChatSettings::read(r)?)
		} else {
			None
		};
		let members = if chat_type == CHAT_TYPE_WHISPER {
			Some(WhisperMembers {
				first: r.string()?,
				second: r.string()?,
			})
		} else {
			None
		};
		Ok(Self {
			chat_type,
			tab,
			chat,
			settings,
			members,
		})
	}

	/// Writes the join.
	pub fn write(&self, w: &mut Writer) {
		w.i32(self.chat_type);
		w.u16(self.tab);
		w.i32(self.chat);
		w.strict_flag(self.settings.is_some());
		if let Some(settings) = &self.settings {
			settings.write(w);
		}
		match (&self.members, self.chat_type == CHAT_TYPE_WHISPER) {
			(Some(members), true) => {
				w.string(&members.first);
				w.string(&members.second);
			}
			(None, false) => {}
			_ => w.reject(ProtocolError::InvalidValue(
				"whisper members only for a whisper chat",
			)),
		}
	}
}

/// A player leaves a chat (id 271, server to client), spec H1.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChatLeave {
	/// Chat id.
	pub chat: i32,
	/// Chat type.
	pub chat_type: i32,
}

impl ChatLeave {
	/// Reads the packet.
	pub fn read(r: &mut Reader) -> Result<Self> {
		Ok(Self {
			chat: r.i32()?,
			chat_type: r.i32()?,
		})
	}

	/// Writes the packet.
	pub fn write(&self, w: &mut Writer) {
		w.i32(self.chat);
		w.i32(self.chat_type);
	}
}

/// A chat tab added (id 275) or removed (id 276), server to client, spec H1.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChatTabId {
	/// Tab id.
	pub tab: u16,
}

impl ChatTabId {
	/// Reads the packet.
	pub fn read(r: &mut Reader) -> Result<Self> {
		Ok(Self { tab: r.u16()? })
	}

	/// Writes the packet.
	pub fn write(&self, w: &mut Writer) {
		w.u16(self.tab);
	}
}

/// The name a player searched for in a chat does not exist (id 278, server to client), spec H1.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlayerNotFound {
	/// The name searched.
	pub name: String,
}

impl PlayerNotFound {
	/// Reads the packet.
	pub fn read(r: &mut Reader) -> Result<Self> {
		Ok(Self { name: r.string()? })
	}

	/// Writes the packet.
	pub fn write(&self, w: &mut Writer) {
		w.string(&self.name);
	}
}

/// A chat line (id 272 client to server, 273 server to client), spec H2. The per-chat tail stays in the packet's tail.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChatMessage {
	/// Chat id.
	pub chat: i32,
	/// Author name.
	pub author: String,
	/// Text.
	pub text: String,
}

impl ChatMessage {
	/// Reads the line.
	pub fn read(r: &mut Reader) -> Result<Self> {
		Ok(Self {
			chat: r.i32()?,
			author: r.string()?,
			text: r.string()?,
		})
	}

	/// Writes the line.
	pub fn write(&self, w: &mut Writer) {
		w.i32(self.chat);
		w.string(&self.author);
		w.string(&self.text);
	}
}

/// Start of a private chat (id 274, client to server), spec H3.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StartPrivateChat {
	/// The sender's name.
	pub author: String,
	/// The other player's name.
	pub other: String,
}

impl StartPrivateChat {
	/// Reads the packet.
	pub fn read(r: &mut Reader) -> Result<Self> {
		Ok(Self {
			author: r.string()?,
			other: r.string()?,
		})
	}

	/// Writes the packet.
	pub fn write(&self, w: &mut Writer) {
		w.string(&self.author);
		w.string(&self.other);
	}
}

/// A typed command line with its leading slash (id 113, client to server), spec H4.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChatCommand {
	/// The line.
	pub text: String,
}

impl ChatCommand {
	/// Reads the line.
	pub fn read(r: &mut Reader) -> Result<Self> {
		Ok(Self { text: r.string()? })
	}

	/// Writes the line.
	pub fn write(&self, w: &mut Writer) {
		w.string(&self.text);
	}
}
