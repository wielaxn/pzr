"""Reference model of the per-square light colour (spec/render/lighting.md, rules Li8 and later), written from oracle numbers only.

Kept apart from the checker so an implementer can read it as an executable form of the spec. Light values are bytes (0..255) held as
fractions of 255; the game's own arithmetic is 32-bit floats and the byte is the floor of the product, which `to_byte` follows.
"""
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


NIGHT_VISION_AMBIENT_FLOOR = 0.2     # Li23: with the Night Vision trait the ambient value reads at least this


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
