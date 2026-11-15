//! How the played character is dressed to be drawn (spec/sim/live-start.md LS17, spec/sim/player-creation.md PF2): what it wears and the look of its description.
//! Read from the character itself when asked, never kept: the clothes are the character's own items.

use pz_entities::hecs::Entity;
use pz_lua_classes::support::client::SharedClient;
use pz_lua_classes::support::client::human_look::HumanLook;
use pz_lua_classes::support::host::Host;

/// One garment worn, with how it is drawn.
#[derive(Clone, Debug, PartialEq)]
pub struct WornGarment {
	/// The item script's full type (`Base.Trousers_Police`).
	pub item_type: String,
	/// The body location it is worn at (`base:pants`).
	pub location: String,
	pub tint: [f32; 3],
	pub base_texture: i32,
	pub texture_choice: i32,
	pub decal: Option<String>,
}

/// The sex, the hair, beard and skin of the description and the clothes the character wears now.
#[derive(Clone, Debug, PartialEq)]
pub struct CharacterDress {
	pub female: bool,
	pub look: HumanLook,
	/// The clothes worn, in the order of the worn list.
	pub worn: Vec<WornGarment>,
}

impl CharacterDress {
	/// What `player` wears and the description's look; none when the world cannot be read now.
	pub fn of(
		host: &Host,
		client: &SharedClient,
		player: Entity,
	) -> Option<CharacterDress> {
		let world = host.world().ok()?;
		let inventory = world.inventory_of(player).ok()?;
		let items = world.items();
		let worn = items
			.worn_entries(inventory)
			.iter()
			.map(|worn| {
				let item = items.item(worn.item);
				let visual = item.visual();
				WornGarment {
					item_type: item.full_type().to_owned(),
					location: worn.location.clone(),
					tint: visual.map_or([1.0; 3], |look| look.tint()),
					base_texture: visual.map_or(-1, |look| look.base_texture()),
					texture_choice: visual.map_or(-1, |look| look.texture_choice()),
					decal: None,
				}
			})
			.collect();
		Some(CharacterDress {
			female: client.survivor.borrow().female,
			look: client.human_look.borrow().clone(),
			worn,
		})
	}
}
