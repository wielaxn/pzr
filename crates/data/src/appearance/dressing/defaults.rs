//! The default clothing an outfit adds when it names no pants or no top: lists of clothing item names, as the
//! game's Lua defines them (`DefaultClothing`). spec: data.clothing.outfits.001 O7.

use pz_core::rng::WorldRng;

/// How a default garment is coloured.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColourForm {
    Hue,
    Tint,
    Texture,
}

/// The clothing item names of one garment, per colour form.
#[derive(Debug, Clone, Default)]
pub struct GarmentForms {
    pub hue: Vec<String>,
    pub texture: Vec<String>,
    pub tint: Vec<String>,
}

impl GarmentForms {
    fn list(&self, form: ColourForm) -> &[String] {
        match form {
            ColourForm::Hue => &self.hue,
            ColourForm::Texture => &self.texture,
            ColourForm::Tint => &self.tint,
        }
    }

    /// One entry of the form's list, chosen uniformly; nothing when the list is empty.
    pub fn pick(&self, form: ColourForm, rng: &mut WorldRng) -> Option<&str> {
        let list = self.list(form);
        let index = random_index(rng, list.len())?;
        Some(list[index].as_str())
    }
}

/// The four default garments.
#[derive(Debug, Clone, Default)]
pub struct DefaultClothing {
    pub pants: GarmentForms,
    pub tshirt: GarmentForms,
    pub tshirt_decal: GarmentForms,
    pub vest: GarmentForms,
}

/// A uniform index below `len`; nothing for an empty list.
pub fn random_index(rng: &mut WorldRng, len: usize) -> Option<usize> {
    (len > 0).then(|| rng.below(len as u64) as usize)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_empty_or_missing_list_picks_nothing_and_a_list_is_picked_uniformly() {
        let forms = GarmentForms {
            tint: vec!["A".into(), "B".into()],
            ..GarmentForms::default()
        };
        let mut rng = WorldRng::from_seed(1);
        assert_eq!(forms.pick(ColourForm::Hue, &mut rng), None);
        let firsts = (0..2000)
            .filter(|_| forms.pick(ColourForm::Tint, &mut rng) == Some("A"))
            .count();
        assert!((850..1150).contains(&firsts), "{firsts}");
    }
}
