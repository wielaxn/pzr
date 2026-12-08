"""Model of the armour a zombie's worn clothes put into a melee hit's damage number D (spec/sim/weapon-melee.md WM8a and WM6).

Pure functions over the install's files (class A: clothing outfits, item scripts, the guid table) and a random generator you pass in.
The install is read from `.local/oracle-install/media` unless `PZR_INSTALL_MEDIA` names another folder. Nothing here is game code.

What it models, in the order the game does it for a zombie made by an outfit call with no chance of being female:
  1. the outfit's worn garments (clothing-outfits O3 to O7: the default pants and top, each reference present with its probability,
     one of its alternatives chosen with equal chance);
  2. the holes a fresh zombie gets (WM8a: 16 tries, each 1 in 4, at a part drawn from the 18 of the body, the outermost garment that covers the
     part and has no hole there takes it; a garment that cannot have holes absorbs the try without one);
  3. the armour of the part a melee hit draws (uniform over the ten parts from the left hand to the neck): half the scratch defense plus the
     bite defense of every worn garment covering the part without a hole there, times the sandbox factor 2, cut at 85, and the damage is
     multiplied by |1 - that / 100| (clothing D1, D2, D3, D5).
"""
import os
import random
import re
import xml.etree.ElementTree as ET
from functools import lru_cache
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
MEDIA = Path(os.environ.get("PZR_INSTALL_MEDIA", ROOT / ".local" / "oracle-install" / "media"))

PARTS = ["Hand_L", "Hand_R", "ForeArm_L", "ForeArm_R", "UpperArm_L", "UpperArm_R", "Torso_Upper", "Torso_Lower", "Head", "Neck",
         "Groin", "UpperLeg_L", "UpperLeg_R", "LowerLeg_L", "LowerLeg_R", "Foot_L", "Foot_R", "Back"]
HIT_PARTS = PARTS[:10]           # a melee hit on a standing zombie draws one of these ten with equal chance
BODY_PARTS_FOR_HOLES = 18        # the draw of a hole's part covers every part including the back

ARMOUR_FACTOR = 2.0              # sandbox ZombiesArmorFactor, stock value
MAX_DEFENSE = 85                 # sandbox ZombiesMaxDefense, stock value
SCRATCH_SHARE = 0.5              # the scratch defense counts half, the bite defense whole
HOLE_TRIES_PER_LOOP = 8          # tries per loop at world age under one month
HOLE_LOOPS = 2
HOLE_ONE_IN = 4                  # each try happens with chance 1 in 4

# parts each word of a script's BloodLocation covers: spec/sim/clothing.md D2 (measured on all 1,395 items)
_BASE = {
    "ShirtNoSleeves": ["Torso_Upper", "Torso_Lower", "Back"],
    "ShortsShort": ["Groin", "UpperLeg_L", "UpperLeg_R"],
}
COVERED = {
    "Head": ["Head"], "FullHelmet": ["Head"], "Neck": ["Neck"], "UpperBody": ["Torso_Upper"], "LowerBody": ["Torso_Lower"],
    "ShirtNoSleeves": _BASE["ShirtNoSleeves"], "JumperNoSleeves": _BASE["ShirtNoSleeves"],
    "Shirt": _BASE["ShirtNoSleeves"] + ["UpperArm_L", "UpperArm_R"],
    "Apron": ["Torso_Upper", "Torso_Lower", "UpperLeg_L", "UpperLeg_R"],
    "ShortsShort": _BASE["ShortsShort"], "Trousers": _BASE["ShortsShort"] + ["LowerLeg_L", "LowerLeg_R"],
    "Groin": ["Groin"], "Shoes": ["Foot_L", "Foot_R"], "Hands": ["Hand_L", "Hand_R"], "UpperArms": ["UpperArm_L", "UpperArm_R"],
    "LowerArms": ["ForeArm_L", "ForeArm_R"], "UpperLegs": ["UpperLeg_L", "UpperLeg_R"], "LowerLegs": ["LowerLeg_L", "LowerLeg_R"],
    "Bag": ["Back"],
}
COVERED["ShirtLongSleeves"] = COVERED["Shirt"] + ["ForeArm_L", "ForeArm_R"]
COVERED["Jumper"] = COVERED["ShirtLongSleeves"]
COVERED["Jacket"] = COVERED["ShirtLongSleeves"] + ["Neck"]
COVERED["LongJacket"] = COVERED["Jacket"] + ["Groin", "UpperLeg_L", "UpperLeg_R"]
for _single in PARTS[:17]:
    COVERED[_single] = [_single]

DEFAULT_PANTS = "Trousers_DefaultTEXTURE_HUE"      # the hue form (the stock's outfits allow it unless they say otherwise)
DEFAULT_TOPS = ["Tshirt_DefaultTEXTURE_TINT", "Vest_DefaultTEXTURE_TINT"]


@lru_cache(maxsize=None)
def clothing_scripts():
    """Item name -> dict of the script's keys, for the clothing items."""
    text = (MEDIA / "scripts/generated/items/clothing.txt").read_text(encoding="utf-8-sig")
    items = {}
    for match in re.finditer(r"\n    item (\w+)\s*\{(.*?)\n    \}", text, re.S):
        items[match.group(1)] = {k: v.strip() for k, v in re.findall(r"(\w+)\s*=\s*([^,\n]*),", match.group(2))}
    return items


@lru_cache(maxsize=None)
def item_by_clothing_file():
    return {keys["ClothingItem"]: name for name, keys in clothing_scripts().items() if "ClothingItem" in keys}


@lru_cache(maxsize=None)
def guid_to_file():
    root = ET.parse(MEDIA / "fileGuidTable.xml").getroot()
    return {f.find("guid").text.lower(): f.find("path").text.split("/")[-1][:-4] for f in root.findall("files")}


@lru_cache(maxsize=None)
def outfit_element(name, female):
    root = ET.parse(MEDIA / "clothing/clothing.xml").getroot()
    for element in root.findall("m_FemaleOutfits" if female else "m_MaleOutfits"):
        if element.find("m_Name").text == name:
            return element
    raise KeyError(name)


class Garment:
    """One worn item: the parts it covers with (bite, scratch) defense, and whether it can have holes."""

    def __init__(self, clothing_file):
        keys = clothing_scripts()[item_by_clothing_file()[clothing_file]]
        words = [w for w in keys.get("BloodLocation", "").split(";") if w]
        covered = []
        for word in words:
            covered += COVERED.get(word, [])
        bite = float(keys.get("BiteDefense", 0))
        scratch = float(keys.get("ScratchDefense", 0))
        neck_modifier = float(keys.get("NeckProtectionModifier", 1))
        self.defense = {p: (bite * (neck_modifier if p == "Neck" else 1), scratch * (neck_modifier if p == "Neck" else 1)) for p in covered}
        self.can_have_holes = keys.get("CanHaveHoles", "true").lower() != "false"
        self.holes = set()
        self.name = clothing_file


def worn_garments(outfit, rng, female=False):
    """The garments of one dressing, in the order they are worn (outermost last)."""
    element = outfit_element(outfit, female)
    files = []
    if element.find("m_Pants") is None:
        files.append(DEFAULT_PANTS)
    if element.find("m_Top") is None:
        files.append(DEFAULT_TOPS[0] if rng.random() < 0.5 else DEFAULT_TOPS[1])
    for reference in element.findall("m_items"):
        candidates = [reference.find("itemGUID").text] + [s.find("itemGUID").text for s in reference.findall("subItems")]
        chosen = rng.choice(candidates)
        probability = reference.find("probability")
        probability = float(probability.text) if probability is not None else 1.0
        if rng.random() <= probability and chosen.lower() in guid_to_file():
            files.append(guid_to_file()[chosen.lower()])
    return [Garment(f) for f in files if f in item_by_clothing_file()]


def add_creation_holes(garments, rng):
    """The holes of a fresh zombie (WM8a)."""
    for _ in range(HOLE_LOOPS):
        for _ in range(HOLE_TRIES_PER_LOOP):
            if rng.randrange(HOLE_ONE_IN) != 0:
                continue
            part = PARTS[rng.randrange(BODY_PARTS_FOR_HOLES)]
            for garment in reversed(garments):
                if part in garment.defense and part not in garment.holes:
                    if garment.can_have_holes:
                        garment.holes.add(part)
                    break


def damage_factor(garments, part):
    bite = sum(g.defense[part][0] for g in garments if part in g.defense and part not in g.holes)
    scratch = sum(g.defense[part][1] for g in garments if part in g.defense and part not in g.holes)
    bite, scratch = min(100.0, bite), min(100.0, scratch)
    total = min((scratch * SCRATCH_SHARE + bite) * ARMOUR_FACTOR, MAX_DEFENSE)
    return abs(1.0 - total / 100.0)


def fresh_zombie(outfit="Generic01", rng=random):
    garments = worn_garments(outfit, rng)
    add_creation_holes(garments, rng)
    return garments


def hit_factor(outfit="Generic01", rng=random, holes=True):
    """The armour factor one melee hit meets on a fresh zombie: a zombie drawn, a part drawn."""
    garments = worn_garments(outfit, rng)
    if holes:
        add_creation_holes(garments, rng)
    return damage_factor(garments, rng.choice(HIT_PARTS))
