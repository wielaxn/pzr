//! The create-player request (id 5, client to server) and the server's answer. The three saved structures inside
//! the request are not in the spec (login-handshake L10, QUESTIONS protocol.login.charcreate.001): this module
//! writes them from what three stock requests (captures cap10 to cap12) show, field by field, and the stock server
//! accepts the result. Fields no capture explains keep their observed values.
//!
//! Layout (big endian, strings are an i16 length and UTF-8):
//!
//! - slot u8, spawn region string
//! - description: 1 as i32, forename, surname, body model ("Kate" or "Male"), female i32, profession, 8 zero bytes,
//!   voice, 4 zero bytes, a count i32 that was 0, 2 and 3 in the captures
//! - worn clothing: count u16, then per item three strings, the tint as 4 f32, two i32, the tint again
//! - visual: a 4-byte head (differs by sex), -1 as i32, skin texture u8, 0xff, beard (men only), hair, three tables
//!   of 18 bytes each (u8 length then bytes, zero for a new character), a 4-byte mark, the hair colour (3 bytes) twice
//! - traits: count i16, then trait names

use pz_protocol::{ProtocolError, Reader, Writer};

const MODEL_WOMAN: &str = "Kate";
const MODEL_MAN: &str = "Male";
const VOICE_WOMAN: &str = "VoiceFemale";
const VOICE_MAN: &str = "VoiceMale";
const HEAD_WOMAN: [u8; 4] = [0x2c, 0x95, 0x40, 0x40];
const HEAD_MAN: [u8; 4] = [0x3c, 0x95, 0x40, 0x40];
const SKIN_TEXTURE_WOMAN: u8 = 2;
const SKIN_TEXTURE_MAN: u8 = 3;
const HAIR_WOMAN: &str = "PonyTailBraids";
const HAIR_MAN: &str = "GrungeyBehindEars";
const BEARD_MAN: &str = "Full";
const BYTE_TABLE_ENTRIES: u8 = 18;
const BYTE_TABLE_COUNT: usize = 3;
const VISUAL_MARK: [u8; 4] = [0, 0, 0, 6];
const DESCRIPTION_MARKER: i32 = 1;
const NO_VALUE: i32 = -1;
const SKIN_TEXTURE_END: u8 = 0xFF;
const UNKNOWN_ZERO_BYTES_AFTER_PROFESSION: usize = 8;
const UNKNOWN_ZERO_BYTES_AFTER_VOICE: usize = 4;
const MARK_BYTES: usize = 4;
const WHITE: [f32; 4] = [1.0, 1.0, 1.0, 1.0];
/// The profession of a character with no job.
pub const UNEMPLOYED: &str = "base:unemployed";
/// The spawn region of the pinned build's default map.
pub const DEFAULT_REGION: &str = "Muldraugh, KY";
/// Hair colour seen in all three stock requests.
pub const DEFAULT_HAIR_COLOR: [u8; 3] = [0x95, 0x40, 0x40];

/// Where the answer holds the position the server chose: after the slot byte and ten bytes of the saved player.
pub const REPLY_POSITION_OFFSET: usize = 11;
const REPLY_POSITION_BYTES: usize = 12;

/// One piece of clothing worn at the start.
#[derive(Debug, Clone, PartialEq)]
pub struct WornItem {
	/// Body location, `base:belt`.
	pub location: String,
	/// Clothing asset name.
	pub clothing: String,
	/// Item type name.
	pub item_type: String,
	/// Tint red, green, blue, alpha.
	pub tint: [f32; 4],
	/// Base texture index, or -1.
	pub base_texture: i32,
	/// Texture choice, or -1.
	pub texture_choice: i32,
}

impl WornItem {
	fn plain(
		location: &str,
		clothing: &str,
		item_type: &str,
	) -> Self {
		Self {
			location: location.to_owned(),
			clothing: clothing.to_owned(),
			item_type: item_type.to_owned(),
			tint: WHITE,
			base_texture: NO_VALUE,
			texture_choice: NO_VALUE,
		}
	}

	fn tinted(
		mut self,
		tint: [f32; 4],
	) -> Self {
		self.tint = tint;
		self
	}
}

/// A plain outfit: belt, shirt, socks, shoes, and trousers or a skirt (what the stock screen starts from).
pub fn default_clothes(female: bool) -> Vec<WornItem> {
	let legs = if female {
		WornItem::plain("base:skirt", "Skirt_Knees", "Item_SkirtGeneric")
			.tinted([0.6, 0.33, 0.3, 1.0])
	} else {
		WornItem::plain("base:pants", "Shorts_LongDenim", "Item_TrousersDenimBlue")
	};
	let mut shoes = WornItem::plain("base:shoes", "Shoes_Random", "Item_Shoes");
	shoes.base_texture = 0;
	vec![
		WornItem::plain("base:belt", "Belt2", "Item_Belt"),
		WornItem::plain("base:tshirt", "Tshirt_PoloTINT", "Item_TshirtGeneric")
			.tinted([0.7, 0.7, 0.7, 1.0]),
		WornItem::plain("base:socks", "Socks_Long", "Item_SocksWhite").tinted([0.6, 0.6, 0.6, 1.0]),
		shoes,
		legs,
	]
}

/// Who the new character is. Options left `None` take the value the stock screen starts with for that sex.
#[derive(Debug, Clone, PartialEq)]
pub struct CharacterSpec {
	/// Given name.
	pub forename: String,
	/// Family name.
	pub surname: String,
	/// Woman (body model "Kate") or man ("Male").
	pub female: bool,
	/// Profession id, `base:unemployed` for none.
	pub profession: String,
	/// Trait names, as the game spells them.
	pub traits: Vec<String>,
	/// Spawn region name from the server's region tables.
	pub region: String,
	/// Character slot, 0 to 3.
	pub slot: u8,
	/// Hair style, or the default for the sex.
	pub hair: Option<String>,
	/// Beard style (men only), or the default.
	pub beard: Option<String>,
	/// Skin texture index, or the default for the sex.
	pub skin_texture: Option<u8>,
	/// Hair colour, three bytes.
	pub hair_color: [u8; 3],
	/// Voice, or the default for the sex.
	pub voice: Option<String>,
	/// Worn clothing, or the default outfit.
	pub clothes: Option<Vec<WornItem>>,
	/// The unexplained count after the voice (0, 2 and 3 in the captures); its value is kept as given.
	pub unknown_count: i32,
}

impl CharacterSpec {
	/// A character with the given names and the stock defaults.
	pub fn new(
		forename: &str,
		surname: &str,
		female: bool,
	) -> Self {
		Self {
			forename: forename.to_owned(),
			surname: surname.to_owned(),
			female,
			profession: UNEMPLOYED.to_owned(),
			traits: Vec::new(),
			region: DEFAULT_REGION.to_owned(),
			slot: 0,
			hair: None,
			beard: None,
			skin_texture: None,
			hair_color: DEFAULT_HAIR_COLOR,
			voice: None,
			clothes: None,
			unknown_count: 0,
		}
	}
}

impl Default for CharacterSpec {
	fn default() -> Self {
		Self::new("Bot", "Walker", false)
	}
}

/// The body of the create-player request for a new character.
pub fn build_request(spec: &CharacterSpec) -> Result<Vec<u8>, ProtocolError> {
	let mut w = Writer::new();
	w.u8(spec.slot);
	w.string(&spec.region);
	write_description(&mut w, spec);
	write_clothes(&mut w, spec);
	write_visual(&mut w, spec);
	w.count_i16(spec.traits.len(), "traits");
	for name in &spec.traits {
		w.string(name);
	}
	w.finish()
}

fn write_description(
	w: &mut Writer,
	spec: &CharacterSpec,
) {
	w.i32(DESCRIPTION_MARKER);
	w.string(&spec.forename);
	w.string(&spec.surname);
	w.string(if spec.female {
		MODEL_WOMAN
	} else {
		MODEL_MAN
	});
	w.i32(i32::from(spec.female));
	w.string(&spec.profession);
	w.bytes(&[0; UNKNOWN_ZERO_BYTES_AFTER_PROFESSION]);
	let voice = spec.voice.as_deref().unwrap_or(if spec.female {
		VOICE_WOMAN
	} else {
		VOICE_MAN
	});
	w.string(voice);
	w.bytes(&[0; UNKNOWN_ZERO_BYTES_AFTER_VOICE]);
	w.i32(spec.unknown_count);
}

fn write_clothes(
	w: &mut Writer,
	spec: &CharacterSpec,
) {
	let clothes = spec.clothes.clone().unwrap_or_else(|| default_clothes(spec.female));
	w.count_u16(clothes.len(), "worn items");
	for item in &clothes {
		w.string(&item.location);
		w.string(&item.clothing);
		w.string(&item.item_type);
		item.tint.iter().for_each(|&v| w.f32(v));
		w.i32(item.base_texture);
		w.i32(item.texture_choice);
		item.tint.iter().for_each(|&v| w.f32(v));
	}
}

fn write_visual(
	w: &mut Writer,
	spec: &CharacterSpec,
) {
	w.bytes(&if spec.female {
		HEAD_WOMAN
	} else {
		HEAD_MAN
	});
	w.i32(NO_VALUE);
	w.u8(spec.skin_texture.unwrap_or(if spec.female {
		SKIN_TEXTURE_WOMAN
	} else {
		SKIN_TEXTURE_MAN
	}));
	w.u8(SKIN_TEXTURE_END);
	if !spec.female {
		w.string(spec.beard.as_deref().unwrap_or(BEARD_MAN));
	}
	w.string(spec.hair.as_deref().unwrap_or(if spec.female {
		HAIR_WOMAN
	} else {
		HAIR_MAN
	}));
	for _ in 0..BYTE_TABLE_COUNT {
		w.u8(BYTE_TABLE_ENTRIES);
		w.bytes(&[0; BYTE_TABLE_ENTRIES as usize]);
	}
	w.bytes(&VISUAL_MARK);
	w.bytes(&spec.hair_color);
	w.bytes(&spec.hair_color);
}

/// Reads a request written by [`build_request`] or by the stock client. Fails on a layout it does not know.
pub fn parse_request(body: &[u8]) -> Result<CharacterSpec, ProtocolError> {
	let mut r = Reader::new(body);
	let mut spec = CharacterSpec {
		slot: r.u8()?,
		region: r.string()?,
		..CharacterSpec::default()
	};
	read_description(&mut r, &mut spec)?;
	spec.clothes = Some(read_clothes(&mut r)?);
	read_visual(&mut r, &mut spec)?;
	let trait_count = r.count_i16()?;
	spec.traits = r.list(trait_count, |r| r.string())?;
	r.finish()?;
	Ok(spec)
}

fn read_description(
	r: &mut Reader,
	spec: &mut CharacterSpec,
) -> Result<(), ProtocolError> {
	r.i32()?;
	spec.forename = r.string()?;
	spec.surname = r.string()?;
	let model = r.string()?;
	spec.female = r.i32()? != 0;
	if (model == MODEL_WOMAN) != spec.female {
		return Err(ProtocolError::InvalidValue("body model does not match the sex"));
	}
	spec.profession = r.string()?;
	r.take(UNKNOWN_ZERO_BYTES_AFTER_PROFESSION)?;
	spec.voice = Some(r.string()?);
	r.take(UNKNOWN_ZERO_BYTES_AFTER_VOICE)?;
	spec.unknown_count = r.i32()?;
	Ok(())
}

fn read_clothes(r: &mut Reader) -> Result<Vec<WornItem>, ProtocolError> {
	let count = usize::from(r.u16()?);
	r.list(count, |r| {
		let (location, clothing, item_type) = (r.string()?, r.string()?, r.string()?);
		let tint = [r.f32()?, r.f32()?, r.f32()?, r.f32()?];
		let (base_texture, texture_choice) = (r.i32()?, r.i32()?);
		r.take(16)?;
		Ok(WornItem {
			location,
			clothing,
			item_type,
			tint,
			base_texture,
			texture_choice,
		})
	})
}

fn read_visual(
	r: &mut Reader,
	spec: &mut CharacterSpec,
) -> Result<(), ProtocolError> {
	let head = r.take(4)?;
	if head != HEAD_WOMAN && head != HEAD_MAN {
		return Err(ProtocolError::InvalidValue("unknown visual head"));
	}
	r.i32()?;
	spec.skin_texture = Some(r.u8()?);
	r.u8()?;
	if !spec.female {
		spec.beard = Some(r.string()?);
	}
	spec.hair = Some(r.string()?);
	for _ in 0..BYTE_TABLE_COUNT {
		if r.u8()? != BYTE_TABLE_ENTRIES {
			return Err(ProtocolError::InvalidValue("unexpected byte table size"));
		}
		r.take(usize::from(BYTE_TABLE_ENTRIES))?;
	}
	r.take(MARK_BYTES)?;
	spec.hair_color = [r.u8()?, r.u8()?, r.u8()?];
	r.take(3)?;
	Ok(())
}

/// The position the server chose, from the body of the create-player answer (a tile centre such as 10776.5,
/// 9764.5, 0). `None` when the answer is too short.
pub fn placed_position(answer_body: &[u8]) -> Option<(f32, f32, f32)> {
	let bytes =
		answer_body.get(REPLY_POSITION_OFFSET..REPLY_POSITION_OFFSET + REPLY_POSITION_BYTES)?;
	let value = |i: usize| f32::from_be_bytes([bytes[i], bytes[i + 1], bytes[i + 2], bytes[i + 3]]);
	Some((value(0), value(4), value(8)))
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn a_built_request_reads_back_to_the_same_bytes() {
		for female in [false, true] {
			let mut spec = CharacterSpec::new("Ada", "Test", female);
			spec.traits = vec!["Brave".to_owned(), "Lucky".to_owned()];
			let bytes = build_request(&spec).unwrap();
			let again = build_request(&parse_request(&bytes).unwrap()).unwrap();
			assert_eq!(bytes, again);
		}
	}

	#[test]
	fn the_request_starts_with_the_slot_and_the_region_name() {
		let bytes = build_request(&CharacterSpec::default()).unwrap();
		assert_eq!(bytes[0], 0);
		assert_eq!(&bytes[1..3], &(DEFAULT_REGION.len() as i16).to_be_bytes());
		assert_eq!(&bytes[3..3 + DEFAULT_REGION.len()], DEFAULT_REGION.as_bytes());
	}

	#[test]
	fn the_answer_position_is_read_after_the_ten_byte_gap() {
		let mut answer = vec![0u8; REPLY_POSITION_OFFSET];
		for value in [10776.5f32, 9764.5, 0.0] {
			answer.extend_from_slice(&value.to_be_bytes());
		}
		assert_eq!(placed_position(&answer), Some((10776.5, 9764.5, 0.0)));
		assert_eq!(placed_position(&answer[..20]), None);
	}
}
