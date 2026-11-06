"""Reference model of the per-square light colour (spec/render/lighting.md, rules Li8 and later), written from oracle numbers only.

Kept apart from the checker so an implementer can read it as an executable form of the spec. Light values are bytes (0..255) held as
fractions of 255; the game's own arithmetic is 32-bit floats and the byte is the floor of the product, which `to_byte` follows.
"""
import math

import numpy as np

F32 = np.float32
OCTAGON = F32(np.sqrt(2.0) - 1.0)        # the lamp distance: the larger offset plus this share of the smaller one


def to_byte(v):
    """The byte the client stores for a light fraction: floor of 255 times the 32-bit value (a tiny rounding down is part of the rule)."""
    return np.floor(np.asarray(v, dtype=np.float32) * F32(255.0)).astype(int)


def lamp_distance(dx, dy):
    """Li8: distance from a lamp's square in squares, the octagon form: max + (sqrt 2 - 1) * min of the absolute offsets."""
    a, b = np.abs(np.asarray(dx, dtype=np.float32)), np.abs(np.asarray(dy, dtype=np.float32))
    return np.maximum(a, b) + OCTAGON * np.minimum(a, b)


def lamp_strength(dx, dy, radius):
    """Li8: 1 at the lamp, falling in a straight line to 0 at `radius`, 0 beyond."""
    d = lamp_distance(dx, dy)
    return np.maximum(F32(0.0), F32(1.0) - d / F32(radius))


def lamp_light(dx, dy, radius, rgb):
    """The light one lamp gives a square, per channel as bytes."""
    s = lamp_strength(dx, dy, radius)
    return np.stack([to_byte(s * F32(c)) for c in rgb], axis=-1)


def stack(lights):
    """Li9: several sources on one square: the larger value per channel (they do not add)."""
    out = lights[0]
    for l in lights[1:]:
        out = np.maximum(out, l)
    return out


# ---------------------------------------------------------------- the light of open ground (Li10)
GROUND_BASE = F32(0.3)         # Li10: ground light at ambient 0 and night strength 0 with a white colour
GROUND_PER_AMBIENT = F32(1.7)  # Li10: rise per unit of the ambient value
NIGHT_LIFT = F32(0.1125)       # Li10: night strength lifts the part of the range that ambient has not used (0.1125 x night x (1 - ambient))


# Li10 (extended): the base depends on the sandbox option "darkness during night" (1 pitch black .. 4 bright, default 3), the per-ambient rise is what is left up to 2.0 at ambient 1,
# and the night lift is 0.15 x the moon's float of the date (0, 0.25, 0.5, 0.75, 1 over the eight phases; the default start date has 0.75, which gives the 0.1125 above).
NIGHT_DARKNESS_BASE = {1: 0.0, 2: 0.14, 3: 0.30, 4: 0.50}
GROUND_AT_FULL_AMBIENT = 2.0
MOON_LIFT = 0.15


NIGHT_VISION_AMBIENT_FLOOR = 0.2     # Li23: with the Night Vision trait the ambient value reads at least this


def ground_gain_for(ambient, night, night_darkness=3, moon=0.75, night_vision=False):
    """Li10 for any value of the sandbox night darkness option and any moon float: base + (2 - base) x ambient + 0.15 x moon x night x (1 - ambient)."""
    a, n = F32(ambient), F32(night)
    if night_vision:
        a = max(a, F32(NIGHT_VISION_AMBIENT_FLOOR))
    base = F32(NIGHT_DARKNESS_BASE[night_darkness])
    return base + (F32(GROUND_AT_FULL_AMBIENT) - base) * a + F32(MOON_LIFT) * F32(moon) * n * (F32(1.0) - a)


def ground_gain(ambient, night, night_vision=False):
    """Li10: the share of the climate's light colour that open ground receives, from the ambient value and the night strength (before the colour and the cap of 1).
    Li23: a player with Night Vision has the ambient value held up to 0.2."""
    a, n = F32(ambient), F32(night)
    if night_vision:
        a = max(a, F32(NIGHT_VISION_AMBIENT_FLOOR))
    return GROUND_BASE + GROUND_PER_AMBIENT * a + NIGHT_LIFT * n * (F32(1.0) - a)


def colour_mix(colour, alpha):
    """Li11: the climate colour acts through its alpha as a blend from white to the colour: 1 - alpha * (1 - c) per channel, alpha held to 0..1."""
    al = F32(min(max(float(alpha), 0.0), 1.0))
    return [F32(1.0) - al * (F32(1.0) - F32(c)) for c in colour]


def reach_order(rgb):
    """Li11: the colour object's red, green, blue reach the squares as blue, green, red (measured with pure red, green and blue colours)."""
    return (rgb[2], rgb[1], rgb[0])


def ground_light(colour, alpha, ambient, night, night_vision=False):
    """Li10, Li11: the bytes (red, green, blue) of open ground, from the climate's global light colour (red, green, blue as the colour object holds them), its alpha,
    the ambient value and the night strength."""
    gain = ground_gain(ambient, night, night_vision)
    mixed = reach_order(colour_mix(colour, alpha))
    return np.array([int(np.floor(min(F32(1.0), m * gain) * F32(255.0))) for m in mixed])


# ---------------------------------------------------------------- sources measured on real objects and items (Li15 to Li18)
WALL_LAMP_RADIUS = 6                              # Li15: lit outdoor wall lamp (sprites lighting_outdoor_01_*)
WALL_LAMP_COLOUR = (255 / 255, 200 / 255, 160 / 255)
FIRE_RADIUS = 5                                   # Li16: a burning fire
FIRE_COLOUR = (255 / 255, 89 / 255, 0.0)
ROOM_LIGHT_BYTES = (229, 216, 209)                # Li17: a lit room light fills its whole room with this colour


def source_light(dx, dy, radius, colour):
    """A lamp-like source of a known colour (fractions 0..1): Li8 falloff with the source's colour."""
    return lamp_light(dx, dy, radius, colour)


# ---------------------------------------------------------------- the picture (Li12, Li13)
LUMA = np.array([0.2126, 0.7152, 0.0722])


def shade_picture_ratio(light):
    """Li12: after the final pass's contrast is undone, a sprite pixel is the sprite's colour times the square's light (a fraction 0..1)."""
    return light


def final_pass_extra_desaturation(img, desaturation, daylight):
    """Li13: after the final pass of final-pass.md the picture is moved toward its own luma by the climate's desaturation value times its daylight strength:
    out = (1 - w) c + w Y(c), w = d x daylight."""
    w = float(desaturation) * float(daylight)
    y = (img @ LUMA)[..., None]
    return (1.0 - w) * img + w * y


# ---------------------------------------------------------------- held light items (Li18)
HELD_LIGHT_K = 2.296                              # fitted: 2.294 to 2.300 reproduce 1,397 squares of 11 items within one byte
HELD_LIGHT_COLOUR = (1.0, 210 / 255, 180 / 255)   # every held light item
HELD_LIGHT_REAR_COS = -0.8                        # between -0.894 (dark) and -0.707 (lit) in the measured squares
# item: (strength, range in squares, cone dot, is a cone), the item's own numbers (Lua-visible getters; the item scripts hold the same)
HELD_LIGHT_ITEMS = {
    "handtorch": (1.8, 15, 0.5, True), "flashlight_anglehead": (1.5, 15, 0.5, True), "penlight": (1.2, 11, 0.75, True), "flashlight_crafted": (1.2, 11, 0.66, True),
    "torch": (2.0, 25, 0.66, True), "lighter": (0.8, 5, 0.5, False), "lighterdisposable": (0.6, 5, 0.5, False), "candlelit": (1.2, 5, 0.5, False),
    "lantern_hurricanelit": (1.5, 15, 0.5, False), "lantern_propane": (2.0, 15, 0.5, False), "lantern_craftedelectric": (1.5, 10, 0.5, False),
}


def held_light_strength(item, ahead, side):
    """Li18: the unclipped strength of a held light at a square `ahead` squares in front of the player's facing and `side` to the side:
    K x strength x (cos(angle) - dot) x (1 - (d / range)^2), d the octagon distance of Li8, zero from the range on and outside the cone; an item that is not a cone has
    no angle (the factor (cos - dot) is replaced by 0.5)."""
    s, rng, dot, cone = HELD_LIGHT_ITEMS[item]
    d = max(abs(ahead), abs(side)) + float(OCTAGON) * min(abs(ahead), abs(side))
    if d >= rng:
        return 0.0
    shape = 0.5
    if cone:
        shape = math.cos(math.atan2(side, ahead)) - dot if (ahead, side) != (0, 0) else 0.0
        if shape <= 0:
            return 0.0
    elif (ahead, side) != (0, 0) and math.cos(math.atan2(side, ahead)) <= HELD_LIGHT_REAR_COS:
        return 0.0                                  # a wedge straight behind the player stays dark
    return HELD_LIGHT_K * s * shape * (1 - (d / rng) ** 2)


def held_light_bytes(item, ahead, side, ground=(0, 0, 0)):
    """Li18: the square's bytes: the ground plus the item's strength times its colour, each channel held to 1 (it adds, unlike a lamp, Li9)."""
    x = held_light_strength(item, ahead, side)
    return tuple(math.floor(255 * min(1.0, g / 255 + x * c)) for g, c in zip(ground, HELD_LIGHT_COLOUR))
