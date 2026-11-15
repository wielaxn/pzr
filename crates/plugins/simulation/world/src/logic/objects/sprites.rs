//! The sprite definitions as a running world holds them while chunks are created (spec map-files.md O2, O5).
//!
//! Making a window changes sprite definitions for the rest of the run (O5). That change lives here, in a value
//! the caller owns and passes to every chunk it creates, so the order of chunk creation is explicit.

use std::collections::HashMap;

use pz_data_tiles::{Sprite, flag_index, object_type_index};

/// A sprite of [`TileSprites`].
pub type SpriteKey = u32;

/// O2: the intact window a smashed or glass-removed window sprite stands for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindowVariant {
	pub intact: SpriteKey,
	pub glass_removed: bool,
}

/// O2, O5: the properties holding the tile index offsets of a window's other sprites.
const SMASHED_OFFSET_KEY: &str = "SmashedTileOffset";
const GLASS_REMOVED_OFFSET_KEY: &str = "GlassRemovedOffset";
const OPEN_OFFSET_KEY: &str = "OpenTileOffset";

/// Indices of the flags and object types the object rules read, looked up once.
#[derive(Debug, Clone, Copy)]
pub(crate) struct RuleNames {
	pub solid_floor: usize,
	pub diamond_floor: usize,
	pub transparent_floor: usize,
	pub entity_script: usize,
	pub window_n: usize,
	pub window_w: usize,
	pub frame_n: usize,
	pub frame_w: usize,
	pub container: usize,
	pub wall_overlay: usize,
	pub floor_overlay: usize,
	pub cut_n: usize,
	pub cut_w: usize,
	pub wall_se: usize,
	pub attached_se: usize,
	pub attached_n: usize,
	pub attached_w: usize,
	pub open: usize,
	pub type_door_w: usize,
	pub type_door_n: usize,
	pub type_door_frame_w: usize,
	pub type_door_frame_n: usize,
	pub type_wall: usize,
}

impl RuleNames {
	fn look_up() -> RuleNames {
		let flag = |name| flag_index(name).unwrap_or(usize::MAX);
		let kind = |name| object_type_index(name).unwrap_or(usize::MAX);
		RuleNames {
			solid_floor: flag("solidfloor"),
			diamond_floor: flag("diamondFloor"),
			transparent_floor: flag("transparentFloor"),
			entity_script: flag("EntityScript"),
			window_n: flag("windowN"),
			window_w: flag("windowW"),
			frame_n: flag("WindowN"),
			frame_w: flag("WindowW"),
			container: flag("container"),
			wall_overlay: flag("WallOverlay"),
			floor_overlay: flag("FloorOverlay"),
			cut_n: flag("cutN"),
			cut_w: flag("cutW"),
			wall_se: flag("WallSE"),
			attached_se: flag("attachedSE"),
			attached_n: flag("attachedN"),
			attached_w: flag("attachedW"),
			open: flag("open"),
			type_door_w: kind("doorW"),
			type_door_n: kind("doorN"),
			type_door_frame_w: kind("doorFrW"),
			type_door_frame_n: kind("doorFrN"),
			type_wall: kind("wall"),
		}
	}
}

/// The sprite name table, by key, with lookups by name and id.
#[derive(Debug, Clone)]
pub struct TileSprites {
	sprites: Vec<Sprite>,
	names: Vec<String>,
	by_name: HashMap<String, SpriteKey>,
	by_id: HashMap<i32, SpriteKey>,
	window_variants: HashMap<SpriteKey, WindowVariant>,
	/// O6 (quirk Q068): whether each sprite has a cut flag in the tile definitions, before any window is made.
	cut_as_defined: Vec<bool>,
	/// Sprites whose definition `make_window` changed since the log was last taken (the catalog's facts cache reads it).
	changed: Vec<SpriteKey>,
	pub(crate) rule: RuleNames,
}

impl TileSprites {
	/// The sprites of a loaded table (tile-definitions), with the window variants of O2 taken from these
	/// definitions as loaded.
	pub fn new(table: HashMap<String, Sprite>) -> TileSprites {
		let mut entries: Vec<(String, Sprite)> = table.into_iter().collect();
		entries.sort_by(|a, b| a.0.cmp(&b.0));
		let mut sprites = TileSprites {
			sprites: Vec::with_capacity(entries.len()),
			names: Vec::with_capacity(entries.len()),
			by_name: HashMap::with_capacity(entries.len()),
			by_id: HashMap::with_capacity(entries.len()),
			window_variants: HashMap::new(),
			cut_as_defined: Vec::new(),
			changed: Vec::new(),
			rule: RuleNames::look_up(),
		};
		for (key, (name, sprite)) in entries.into_iter().enumerate() {
			let key = key as SpriteKey;
			sprites.by_id.entry(sprite.id).or_insert(key);
			sprites.by_name.insert(name.clone(), key);
			sprites.names.push(name);
			sprites.sprites.push(sprite);
		}
		sprites.window_variants = sprites.find_window_variants();
		sprites.cut_as_defined = (0..sprites.sprites.len() as SpriteKey)
			.map(|key| sprites.has(key, sprites.rule.cut_w) || sprites.has(key, sprites.rule.cut_n))
			.collect();
		sprites
	}

	/// O6 (quirk Q068): the sprite has `cutW` or `cutN` as written in the tile definitions; the flags that making a
	/// window adds later do not count.
	pub(crate) fn has_cut_as_defined(
		&self,
		key: SpriteKey,
	) -> bool {
		self.cut_as_defined[key as usize]
	}

	/// The sprites whose definition changed since the last call, in the order they changed (a sprite can appear twice).
	pub(crate) fn take_changed(&mut self) -> Vec<SpriteKey> {
		std::mem::take(&mut self.changed)
	}

	/// How many sprites the table holds; keys run from 0 up to but not including this.
	pub fn len(&self) -> usize {
		self.sprites.len()
	}

	pub fn is_empty(&self) -> bool {
		self.sprites.is_empty()
	}

	pub fn key(
		&self,
		name: &str,
	) -> Option<SpriteKey> {
		self.by_name.get(name).copied()
	}

	/// The tile name of a sprite (its key in the table).
	pub fn name(
		&self,
		key: SpriteKey,
	) -> &str {
		&self.names[key as usize]
	}

	pub fn sprite(
		&self,
		key: SpriteKey,
	) -> &Sprite {
		&self.sprites[key as usize]
	}

	/// The sprite with an id (O14).
	pub fn with_id(
		&self,
		id: i32,
	) -> Option<SpriteKey> {
		self.by_id.get(&id).copied()
	}

	pub(crate) fn has(
		&self,
		key: SpriteKey,
		flag: usize,
	) -> bool {
		self.sprite(key).flags.contains(&flag)
	}

	pub(crate) fn is_type(
		&self,
		key: SpriteKey,
		object_type: usize,
	) -> bool {
		self.sprite(key).object_type == Some(object_type)
	}

	pub(crate) fn property(
		&self,
		key: SpriteKey,
		name: &str,
	) -> Option<&str> {
		self.sprite(key).property(name)
	}

	/// A property read as an integer, 0 when absent or not an integer.
	pub(crate) fn integer_property(
		&self,
		key: SpriteKey,
		name: &str,
	) -> i32 {
		self.property(key, name).and_then(|v| v.trim().parse().ok()).unwrap_or(0)
	}

	/// O2, O9: the sprite named like `key` with its tile index (the number after the last `_`) moved by `offset`.
	pub(crate) fn offset_sprite(
		&self,
		key: SpriteKey,
		offset: i32,
	) -> Option<SpriteKey> {
		let (stem, index) = self.name(key).rsplit_once('_')?;
		let index: i32 = index.trim().parse().ok()?;
		self.key(&format!("{stem}_{}", index.checked_add(offset)?))
	}

	/// O2: the window a placed sprite stands for, when it is a smashed or glass-removed window sprite.
	pub fn window_variant(
		&self,
		key: SpriteKey,
	) -> Option<WindowVariant> {
		self.window_variants.get(&key).copied()
	}

	/// O2: every window sprite's smashed and glass-removed sprites; a sprite that is both counts as glass removed.
	fn find_window_variants(&self) -> HashMap<SpriteKey, WindowVariant> {
		let mut variants: HashMap<SpriteKey, WindowVariant> = HashMap::new();
		for key in 0..self.sprites.len() as SpriteKey {
			if !self.has(key, self.rule.window_w) && !self.has(key, self.rule.window_n) {
				continue;
			}
			for (offset_key, glass_removed) in
				[(SMASHED_OFFSET_KEY, false), (GLASS_REMOVED_OFFSET_KEY, true)]
			{
				let offset = self.integer_property(key, offset_key);
				let Some(variant) =
					(offset != 0).then(|| self.offset_sprite(key, offset)).flatten()
				else {
					continue;
				};
				let earlier_glass = variants.get(&variant).is_some_and(|v| v.glass_removed);
				if glass_removed || !earlier_glass {
					variants.insert(
						variant,
						WindowVariant {
							intact: key,
							glass_removed,
						},
					);
				}
			}
		}
		variants
	}

	/// O5: making a window changes the definitions for the rest of the run: the window sprite's cut flags become
	/// those of its side with its window flag, and its open, smashed and glass-removed sprites (the smashed one
	/// when it has no glass-removed offset) take every property, flag and the object type of the window sprite.
	pub(crate) fn make_window(
		&mut self,
		key: SpriteKey,
	) {
		self.changed.push(key);
		let rule = self.rule;
		let north = self.has(key, rule.window_n);
		let window = &mut self.sprites[key as usize];
		window.flags.remove(&rule.cut_n);
		window.flags.remove(&rule.cut_w);
		let side = if north {
			[rule.cut_n, rule.window_n]
		} else {
			[rule.cut_w, rule.window_w]
		};
		window.flags.extend(side);
		let smashed = self.offset_sprite(key, self.integer_property(key, SMASHED_OFFSET_KEY));
		let opened = self.offset_sprite(key, self.integer_property(key, OPEN_OFFSET_KEY));
		let glass = if self.property(key, GLASS_REMOVED_OFFSET_KEY).is_some() {
			self.offset_sprite(key, self.integer_property(key, GLASS_REMOVED_OFFSET_KEY))
		} else {
			smashed
		};
		let source = self.sprites[key as usize].clone();
		for other in [smashed, opened, glass].into_iter().flatten() {
			if other != key {
				self.changed.push(other);
				let target = &mut self.sprites[other as usize];
				target.properties.extend(
					source.properties.iter().map(|(name, text)| (name.clone(), text.clone())),
				);
				target.flags.extend(source.flags.iter().copied());
				target.object_type = source.object_type;
			}
		}
	}
}
