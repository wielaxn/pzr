//! The weapon a shove or a stomp uses: the bare hands of the install's item scripts (spec player-combat PA3, PA12, PA13; weapon-equip WE9).

use pz_items::weapon::WeaponScript;

/// The numbers of the bare-hands weapon (`Base.BareHands`): the reach, the cone, the damage range and the push-back of every shove and stomp,
/// whatever the hands hold. The item scripts are loaded by the Lua host, which fills it when the game has them; until then a shove reaches nobody.
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct BareHandsWeapon(pub Option<WeaponScript>);
