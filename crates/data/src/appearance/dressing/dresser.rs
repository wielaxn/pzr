//! Wearing an outfit by name. spec: data.clothing.outfits.001 O4 to O9, D4.

use pz_core::rng::WorldRng;

use super::choose::{chance_is_met, pick_candidate};
use super::colour::{Tint, random_hue, random_tint};
use super::defaults::{ColourForm, DefaultClothing, GarmentForms, random_index};
use super::locations::BodyLocations;
use super::scripts::ClothingScripts;
use super::worn::{WornItem, WornItems};
use crate::appearance::clothing_item::ClothingItemAsset;
use crate::appearance::data::AppearanceData;
use crate::appearance::files::GAME_SOURCE_ID;
use crate::appearance::guid_table::with_source_prefix;
use crate::appearance::outfits::Outfit;

/// O7: the chance that a default top is a vest rather than a T-shirt.
const VEST_SHARE: f64 = 0.5;
/// O7: the chance that a default T-shirt is the decal T-shirt, when allowed and the torso is visible.
const DECAL_TSHIRT_SHARE: f64 = 0.25;
/// O5: the position kept for a list with nothing to pick.
const NO_TEXTURE: i32 = -1;

/// Options of the world that change what is drawn.
#[derive(Debug, Clone, Copy)]
pub struct DressSettings {
    /// The sandbox option `NoBlackClothes` (default true): random colours are not darker than 0.2.
    pub no_black_clothes: bool,
}

impl Default for DressSettings {
    fn default() -> DressSettings {
        DressSettings {
            no_black_clothes: true,
        }
    }
}

/// Dresses characters in outfits from the appearance data and the tables the game's Lua defines.
pub struct Dresser<'a> {
    pub data: &'a AppearanceData,
    pub scripts: &'a ClothingScripts,
    pub locations: &'a BodyLocations,
    pub defaults: &'a DefaultClothing,
    pub settings: DressSettings,
}

impl Dresser<'_> {
    /// O6: the garments worn after dressing in the named outfit. An unknown name, a blank name or the other sex's
    /// outfit gives nothing.
    pub fn dress(&self, outfit_name: &str, female: bool, rng: &mut WorldRng) -> WornItems {
        let mut worn = WornItems::default();
        let Some(outfit) = self.data.outfits.find(outfit_name, female) else {
            return worn;
        };
        let active = self.active_items(outfit, rng);
        let torso_visible = !active.iter().any(|asset| asset.hides_torso());
        if outfit.pants {
            self.wear_default_pants(outfit, rng, &mut worn);
        }
        if outfit.top {
            self.wear_default_top(outfit, torso_visible, rng, &mut worn);
        }
        for asset in active {
            self.wear_with_spawned(asset, rng, &mut worn);
        }
        worn
    }

    /// O3, O4: the clothing items the outfit's references give this time, in file order.
    fn active_items(&self, outfit: &Outfit, rng: &mut WorldRng) -> Vec<&ClothingItemAsset> {
        let mut active = Vec::new();
        for reference in &outfit.items {
            let candidate =
                pick_candidate(reference, rng).and_then(|guid| self.data.asset_of_guid(guid));
            let met = chance_is_met(reference.probability, rng);
            if let Some(asset) = candidate.filter(|asset| asset.is_ready() && met) {
                active.push(asset);
            }
        }
        active
    }

    /// O7: the pants form is hue, else tint, else texture.
    fn wear_default_pants(&self, outfit: &Outfit, rng: &mut WorldRng, worn: &mut WornItems) {
        let form = if outfit.allow_pants_hue {
            ColourForm::Hue
        } else if outfit.allow_pants_tint {
            ColourForm::Tint
        } else {
            ColourForm::Texture
        };
        self.wear_default(&self.defaults.pants, form, rng, worn);
    }

    /// O7: a vest half of the time, else a T-shirt, which is the decal T-shirt a quarter of the time when allowed
    /// and the torso is visible.
    fn wear_default_top(
        &self,
        outfit: &Outfit,
        torso_visible: bool,
        rng: &mut WorldRng,
        worn: &mut WornItems,
    ) {
        let form = if outfit.allow_top_tint {
            ColourForm::Tint
        } else {
            ColourForm::Texture
        };
        let garment = if rng.chance(VEST_SHARE) {
            &self.defaults.vest
        } else if outfit.allow_tshirt_decal && torso_visible && rng.chance(DECAL_TSHIRT_SHARE) {
            &self.defaults.tshirt_decal
        } else {
            &self.defaults.tshirt
        };
        self.wear_default(garment, form, rng, worn);
    }

    fn wear_default(
        &self,
        garment: &GarmentForms,
        form: ColourForm,
        rng: &mut WorldRng,
        worn: &mut WornItems,
    ) {
        let Some(asset) = garment
            .pick(form, rng)
            .and_then(|name| self.data.asset_of_clothing_item(name))
            .filter(|asset| asset.is_ready())
        else {
            return;
        };
        self.wear_with_spawned(asset, rng, worn);
    }

    /// O6, O9: wears an item, then each item its `m_SpawnWith` guids name in the game's guids (those do not spawn
    /// more items).
    fn wear_with_spawned(
        &self,
        asset: &ClothingItemAsset,
        rng: &mut WorldRng,
        worn: &mut WornItems,
    ) {
        let Some(item) = self.new_worn_item(asset, rng) else {
            return;
        };
        worn.put_on(item.clone(), self.locations);
        for spawn_guid in &asset.spawn_with {
            let game_guid = with_source_prefix(GAME_SOURCE_ID, spawn_guid);
            let Some(spawned) = self.data.asset_of_guid(&game_guid).filter(|a| a.is_ready()) else {
                continue;
            };
            if let Some(copy) = self.spawned_item(spawned, &item) {
                worn.put_on(copy, self.locations);
            }
        }
    }

    /// O6: the garment for an asset, drawn with its own random look; nothing without a script or a slot.
    fn new_worn_item(&self, asset: &ClothingItemAsset, rng: &mut WorldRng) -> Option<WornItem> {
        let mut item = self.blank_item(asset)?;
        item.hue = if asset.allow_random_hue {
            random_hue(rng)
        } else {
            0.0
        };
        item.tint = if asset.allow_random_tint {
            random_tint(rng, self.settings.no_black_clothes)
        } else {
            Tint::WHITE
        };
        item.base_texture = picked_position(asset.base_textures.len(), rng);
        item.texture_choice = picked_position(asset.texture_choices.len(), rng);
        item.decal = self.picked_decal(asset, rng);
        Some(item)
    }

    /// O9: a spawned garment takes the look of the item it came with.
    fn spawned_item(&self, spawned: &ClothingItemAsset, owner: &WornItem) -> Option<WornItem> {
        let mut item = self.blank_item(spawned)?;
        item.hue = owner.hue;
        item.tint = owner.tint;
        item.base_texture = owner.base_texture;
        item.texture_choice = owner.texture_choice;
        item.decal = owner.decal.clone();
        Some(item)
    }

    fn blank_item(&self, asset: &ClothingItemAsset) -> Option<WornItem> {
        let script = self.scripts.get(&asset.name)?;
        let location_index = self.locations.index_of(&script.location)?;
        Some(WornItem {
            item_type: script.item_type.clone(),
            location: script.location.clone(),
            location_index,
            clothing_item_name: asset.name.clone(),
            hue: 0.0,
            tint: Tint::WHITE,
            base_texture: NO_TEXTURE,
            texture_choice: NO_TEXTURE,
            decal: None,
        })
    }

    /// D4: one decal chosen uniformly from the group's expansion, repeats counting as extra chances.
    fn picked_decal(&self, asset: &ClothingItemAsset, rng: &mut WorldRng) -> Option<String> {
        let decals = self.data.decal_names_for(asset);
        let index = random_index(rng, decals.len())?;
        Some(decals[index].clone())
    }
}

/// O5: the position picked in a list (-1 for an empty list).
fn picked_position(len: usize, rng: &mut WorldRng) -> i32 {
    random_index(rng, len).map_or(NO_TEXTURE, |index| index as i32)
}
