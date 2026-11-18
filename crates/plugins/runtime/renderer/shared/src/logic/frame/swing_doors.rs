//! The doors and gates in the middle of their swing: each is drawn from its model at the time of its clip, in place of its flat sprite (spec
//! `spec/render/object-animations.md` OA3, OA4).

use pz_world::ObjectSwing;

use super::gather::RawSquare;
use crate::sprites::SpriteLibrary;
use crate::world::RenderWorld;
use crate::world::cutaway::Place;

/// The clip's time is told apart to the thousandth of a second in the name of the picture made for it.
const MILLISECONDS_PER_SECOND: f32 = 1000.0;
/// The suffix of the name of a sprite replaced by the picture of its model at a time of a clip.
const SWING_SUFFIX: &str = "@swing";

// pzr:dev D1323 a swinging door's picture is lit like a flat sprite (its square's colour, the object's alpha), not by the model shader's own lights
/// Gives each swinging door of the made squares the picture of its model at the time of its clip. `places` are the squares of `raws`, in order.
/// A swing whose square is not made for this picture, or whose door shows no sprite of the list, changes nothing.
pub fn swing_doors(
	raws: &mut [RawSquare],
	places: &[Place],
	swings: &[ObjectSwing],
	library: &mut SpriteLibrary,
	world: &RenderWorld<'_>,
) {
	let models = world.swing_models();
	let doors: Vec<(usize, usize, String, &ObjectSwing)> = swings
		.iter()
		.filter_map(|swing| {
			let place = (swing.pos.x, swing.pos.y, swing.pos.z);
			let square = places.iter().position(|at| *at == place)?;
			let name = object_sprite_name(world, swing)?;
			let sprite = raws.get(square)?.sprites.iter().position(|drawn| drawn.name == name)?;
			models.has_model(&name).then_some((square, sprite, name, swing))
		})
		.collect();
	library.load(doors.iter().filter_map(|(_, _, name, _)| models.skin_sprite(name)));
	for (square, sprite, name, swing) in doors {
		let skin = models.skin_sprite(&name).and_then(|skin| library.get(skin));
		let swung = format!(
			"{name}{SWING_SUFFIX}:{}:{}",
			swing.clip_name(),
			(swing.seconds * MILLISECONDS_PER_SECOND).round() as i32
		);
		let drawn = library.drawn_alone(&swung, || {
			models.picture_at(&name, skin.as_deref(), swing.clip_name(), swing.seconds)
		});
		if drawn {
			let door = &mut raws[square].sprites[sprite];
			door.name = swung;
			// the stock draws a model with its float camera, 0.44 pixel lower than the whole-pixel place (edges-and-shadows.md E3)
			door.late_shifted = true;
		}
	}
}

/// The name of the sprite the swinging object shows in the world.
fn object_sprite_name(
	world: &RenderWorld<'_>,
	swing: &ObjectSwing,
) -> Option<String> {
	let square = world.view().square(swing.pos)?;
	let object = square.objects().nth(swing.index)?;
	Some(world.view().tiles().name(object.sprite()).to_owned())
}
