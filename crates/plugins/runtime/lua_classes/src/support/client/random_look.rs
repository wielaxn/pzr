//! The random look a human visual starts with and gets again when it is cleared: a hair style of the description's sex, a beard style, and one hair colour
//! for hair and beard (measured on the stock, runs `createnames`, `visualclear`: `HumanVisual:clear` and `CreateSurvivor` each draw a style and a colour from the
//! install's lists and the registered colours, take every body picture off and leave the body hair unset; the stock also leaves the skin index at -1, ours keeps the plain look's 0).

use crate::support::client::human_look::{HumanLook, NO_BODY_HAIR};
use crate::support::host::Host;

/// Draws a look for the description's sex. A client with no install has no lists to draw from: its look stays as it was.
// pzr:dev D631 only a client with an install draws the look and the description at random, and the skin index stays 0 where the stock's is -1; the headless host's description stays the plain one its probes expect
pub fn randomise_look(host: &Host) {
	let client = host.client();
	let Some(install) = client.install.borrow().clone() else {
		return;
	};
	let female = client.survivor.borrow().female;
	client.hair_styles.borrow_mut().load_once(Some(&install));
	let (styles, beards) = {
		let book = client.hair_styles.borrow();
		(book.hair_style_names(female), book.beard_style_names())
	};
	let colours = client.hair_colors.borrow().clone();
	let mut look = HumanLook {
		hair_model: pick(host, &styles).unwrap_or_default(),
		beard_model: pick(host, &beards).unwrap_or_default(),
		body_hair_index: NO_BODY_HAIR,
		..HumanLook::default()
	};
	if let Some(colour) = pick(host, &colours) {
		look.hair_colour = colour;
		look.natural_hair_colour = colour;
		look.beard_colour = colour;
		look.natural_beard_colour = colour;
	}
	*client.human_look.borrow_mut() = look;
}

/// An entry of the list, uniform; none for an empty list.
fn pick<T: Clone>(
	host: &Host,
	list: &[T],
) -> Option<T> {
	let at = (host.next_fraction() * list.len() as f64) as usize;
	list.get(at.min(list.len().checked_sub(1)?)).cloned()
}
