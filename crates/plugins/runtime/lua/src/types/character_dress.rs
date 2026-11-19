//! How the played character is dressed to be drawn (spec/sim/live-start.md LS17, spec/sim/player-creation.md PF2): what it wears and the look of its description.
//! Read from the character itself when asked, never kept: the clothes are the character's own items.

use pz_actors::logic::held_hands::{
	AttachedDraw, HandDrawState, HandsHeld, HeldDraw, attached_draws, held_draws,
};
use pz_entities::hecs::Entity;
use pz_lua_classes::support::timed_actions::stack::head_of;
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
	/// The models the hands draw: what is held, or what a running action shows instead (spec held-items HI8 to HI12).
	pub held: Vec<HeldDraw>,
	/// The items hung on the body (belt, holster, back), with the attachment name of their slot (spec HI13).
	pub attached: Vec<AttachedDraw>,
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
		let action = head_of(host, player).ok().flatten();
		let book = host.timed_actions();
		let state = HandDrawState {
			action_override: action.and_then(|id| book.action(id).hand_override.as_ref()),
			..HandDrawState::default()
		};
		let held = held_draws(&items, HandsHeld::of_inventory(&items, inventory), &state);
		let attached = {
			let book = host.attached_book().borrow();
			attached_draws(&items, inventory, &|group, location| {
				book.attachment_name_in(group, location).map(str::to_owned)
			})
		};
		Some(CharacterDress {
			female: client.survivor.borrow().female,
			look: client.human_look.borrow().clone(),
			worn,
			held,
			attached,
		})
	}
}
