//! Which masks a zombie wears that stop its bite (spec player-danger DG4, P1.11).

use crate::logic::looks::dressing::worn::WornItems;

/// P1.11: the masks measured to stop the bite: 0 bites in 2,000 landings behind a zombie wearing each of them. A balaclava and safety goggles
/// still bit (0.387 of 2,000 each). Masks of other types were not tried.
const BITE_STOPPING_MASKS: [&str; 6] = [
	"Base.Hat_DustMask",
	"Base.Hat_SurgicalMask",
	"Base.Hat_BandanaMask",
	"Base.Hat_BandanaMaskTINT",
	"Base.Hat_GasMask",
	"Base.Hat_HockeyMask",
];

/// Whether the zombie in these garments can still bite.
pub fn can_bite_wearing(worn: &WornItems) -> bool {
	!worn
		.items
		.iter()
		.any(|item| BITE_STOPPING_MASKS.contains(&item.item_type.as_str()))
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::logic::looks::dressing::colour::Tint;
	use crate::logic::looks::dressing::worn::WornItem;

	fn wearing(types: &[&str]) -> WornItems {
		WornItems {
			items: types
				.iter()
				.map(|item_type| WornItem {
					item_type: (*item_type).to_owned(),
					location: "base:mask".to_owned(),
					location_index: 0,
					clothing_item_name: String::new(),
					hue: 0.0,
					tint: Tint::WHITE,
					base_texture: -1,
					texture_choice: -1,
					decal: None,
				})
				.collect(),
		}
	}

	// ledger: sim.danger.mask.bite.001
	// spec P1.11: dust, surgical and bandana masks, a gas mask and a hockey mask stop the bite; a balaclava and safety goggles do not.
	#[test]
	fn the_measured_masks_stop_the_bite_and_a_balaclava_or_goggles_do_not() {
		for mask in BITE_STOPPING_MASKS {
			assert!(
				!can_bite_wearing(&wearing(&["Base.Shirt_Denim", mask])),
				"{mask}"
			);
		}
		assert!(can_bite_wearing(&wearing(&["Base.Hat_BalaclavaFull"])));
		assert!(can_bite_wearing(&wearing(&[
			"Base.Glasses_SafetyGoggles",
			"Base.Shirt_Denim"
		])));
		assert!(can_bite_wearing(&WornItems::default()));
	}
}
