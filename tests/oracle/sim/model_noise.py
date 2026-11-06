"""Model of world noise and hearing, written from spec/sim/noise-hearing.md only (rules N1 to N9).
Distances are in tiles; a sound is (radius, volume) made at a whole-number square; a zombie stands at an exact position."""
import math

# N1: radius = volume of the player's own footstep sound by gait; standing makes none; any sneaking gait makes the smallest.
FOOTSTEP = {"sneak": 4, "walk": 7, "run": 11, "sprint": 14}
# N1: the walking footstep radius changes with the player and the place (measured: shod 7, barefoot 4, Lightfoot 5 -> 5, Nimble 5 -> 6, in a room 3).
FOOTSTEP_WALK_VARIANT = {"shod": 7, "barefoot": 4, "lightfoot5": 5, "nimble5": 6, "indoor": 3}
# N10: sounds of things the oracle made happen: (radius, volume).
MAKER = {"shout": (30, 30), "pistol_shot": (100, 30), "window_smash": (10, 20), "zombie_thump": (20, 20)}
# N3: what the zombie's hearing option (the ZombieLore.Hearing statistic of the zombie, 1 to 3) does to the sound's radius.
HEARING_MULTIPLIER = {1: 3.0, 2: 1.0, 3: 0.45}
# N4: the factor on the squared distance for the places the sound and the zombie are in.
SPACE_FACTOR = {"same": 1.0, "other room": 1.2, "inside outside": 1.2 * 1.4}
# N4: one level is this many tiles of distance.
LEVEL_TILES = 3.0


def footstep_radius(inp):
    """N1: the radius (= volume) of a footstep: sneaking 4, walking 7, running 11, sprinting 14."""
    return FOOTSTEP["sneak" if inp.get("sneaking") else inp["gait"]]


def footstep_variant_radius(inp):
    """N1: the walking footstep radius for a variant of the player or the place."""
    return FOOTSTEP_WALK_VARIANT[inp["variant"]]


def maker_noise(inp):
    """N10: (radius, volume) of a measured maker."""
    return MAKER[inp["maker"]]


def distance(inp):
    """N4: sound square (whole numbers) to the zombie's exact position, a level counting LEVEL_TILES tiles."""
    dz = (inp.get("zz", 0) - inp.get("sz", 0)) * LEVEL_TILES
    return math.sqrt((inp["zx"] - inp["sx"]) ** 2 + (inp["zy"] - inp["sy"]) ** 2 + dz ** 2)


def attract(inp):
    """N2 to N4: the value of a sound to a zombie: volume * (1 - factor * d^2 / (radius * multiplier)^2), 0 when negative; the multiplier is the option's."""
    multiplier = inp["multiplier"] if "multiplier" in inp else HEARING_MULTIPLIER[inp["hearing"]]
    reach = inp["radius"] * multiplier
    d = inp["d"] if "d" in inp else distance(inp)
    left = 1.0 - SPACE_FACTOR[inp.get("space", "same")] * d * d / (reach * reach)
    return inp["volume"] * left if left > 0 else 0.0


def hears(inp):
    """N5: a zombie that is not busy with a target responds to a sound whose value for it is above zero."""
    return attract(inp) > 0.0
