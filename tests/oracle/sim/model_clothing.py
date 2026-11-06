"""Model of spec/sim/clothing.md: protection of worn clothing, wearing, holes and patches, hit outcomes. Item data comes from the item scripts
of the install (class A) as kept in the golden item dump (class B); the measured tables are the ones of the spec."""
import glob, json, re
from pathlib import Path
from simcheck import ROOT

PART_NAMES = ["Hand_L", "Hand_R", "ForeArm_L", "ForeArm_R", "UpperArm_L", "UpperArm_R", "Torso_Upper", "Torso_Lower", "Head", "Neck", "Groin",
              "UpperLeg_L", "UpperLeg_R", "LowerLeg_L", "LowerLeg_R", "Foot_L", "Foot_R", "Back"]
NECK = PART_NAMES.index("Neck")
# D2: the parts each BloodLocation word of an item covers (measured on 1,395 items; an item covers the union of its words)
BLOOD_PARTS = {
    "Apron": "Torso_Lower Torso_Upper UpperLeg_L UpperLeg_R", "Bag": "Back", "ForeArm_L": "ForeArm_L", "ForeArm_R": "ForeArm_R", "FullHelmet": "Head", "Groin": "Groin",
    "Hand_L": "Hand_L", "Hand_R": "Hand_R", "Hands": "Hand_L Hand_R", "Head": "Head",
    "Jacket": "Back ForeArm_L ForeArm_R Neck Torso_Lower Torso_Upper UpperArm_L UpperArm_R",
    "Jumper": "Back ForeArm_L ForeArm_R Torso_Lower Torso_Upper UpperArm_L UpperArm_R", "JumperNoSleeves": "Back Torso_Lower Torso_Upper",
    "LongJacket": "Back ForeArm_L ForeArm_R Groin Neck Torso_Lower Torso_Upper UpperArm_L UpperArm_R UpperLeg_L UpperLeg_R",
    "LowerLeg_L": "LowerLeg_L", "LowerLeg_R": "LowerLeg_R", "LowerLegs": "LowerLeg_L LowerLeg_R", "Neck": "Neck",
    "Shirt": "Back Torso_Lower Torso_Upper UpperArm_L UpperArm_R", "ShirtLongSleeves": "Back ForeArm_L ForeArm_R Torso_Lower Torso_Upper UpperArm_L UpperArm_R",
    "ShirtNoSleeves": "Back Torso_Lower Torso_Upper", "Shoes": "Foot_L Foot_R", "ShortsShort": "Groin UpperLeg_L UpperLeg_R",
    "Trousers": "Groin LowerLeg_L LowerLeg_R UpperLeg_L UpperLeg_R", "UpperArm_L": "UpperArm_L", "UpperArm_R": "UpperArm_R", "UpperArms": "UpperArm_L UpperArm_R", "UpperBody": "Torso_Upper",
    "UpperLeg_L": "UpperLeg_L", "UpperLeg_R": "UpperLeg_R",
}
# D6: a patch gives max(base, floor(multiplier x tailoring level)) per kind, by fabric: (bite base, bite multiplier, scratch base, scratch multiplier)
PATCH_RULE = {"Cotton": (0, 0.0, 1, 0.5), "Denim": (1, 0.5, 1, 1.0), "Leather": (1, 1.0, 2, 2.0)}
FABRIC_OF_STRIPS = {"Base.RippedSheets": "Cotton", "Base.DenimStrips": "Denim", "Base.LeatherStrips": "Leather"}
_lines = {}


def lines(full):
    """Lower-case key to text of the item's script lines."""
    if not _lines:
        dump = sorted(glob.glob(str(ROOT / ".local" / "golden" / "items_dump" / "2*" / "snapshots.jsonl")))[-1]
        for line in open(dump):
            x = json.loads(line)
            t = {}
            for ln in x.get("script", []):
                m = re.match(r"\s*(\w+)\s*=\s*([^,]+),?", ln)
                if m:
                    t[m.group(1).lower()] = m.group(2).strip()
            if x.get("full"):
                _lines[x["full"]] = t
    return _lines[full]


def num(full, key, default=0.0):
    v = lines(full).get(key)
    return float(v) if v not in (None, "") else default


def covered_parts(full):
    """Set of body part indexes the item covers (D2)."""
    words = [w.strip() for w in lines(full).get("bloodlocation", "").split(";") if w.strip()]
    names = set()
    for w in words:
        names |= set(BLOOD_PARTS[w].split())
    return {PART_NAMES.index(n) for n in names}


def condition_max(full):
    return int(num(full, "conditionmax", 10))


def can_have_holes(full):
    return lines(full).get("canhaveholes", "true") != "false"


def item_defense(full, part, kind):
    """D1: the item's own defense at one part (kind 'bite', 'scratch' or 'bullet'), condition full, no hole."""
    if part not in covered_parts(full):
        return 0.0
    v = num(full, kind + "defense")
    if part == NECK:
        v *= num(full, "neckprotectionmodifier", 1.0)
    return v


class Outfit:
    """Worn items of one character with their condition, holes (by part) and patches (by part, fabric)."""
    def __init__(self, tailoring=0):
        self.items = []
        self.tailoring = tailoring

    def wear(self, full, condition=None):
        it = {"full": full, "cond": condition_max(full) if condition is None else condition, "holes": set(), "lost": set(), "patches": {}}
        self.items.append(it)
        return it

    def add_hole(self, it, part):
        """C2: a hole at a part the item covers (and can have holes at): the item loses the condition of one hole. Returns whether a hole was made."""
        full = it["full"]
        if part not in covered_parts(full) or not can_have_holes(full) or part in it["holes"]:
            return False
        it["holes"].add(part)
        it["cond"] = max(0, it["cond"] - condition_loss_per_hole(full))
        return True

    def patch_value(self, fabric, kind):
        """D6: defense of one patch at the wearer's tailoring level."""
        if kind == "bullet":
            return 0.0
        bb, bm, sb, sm = PATCH_RULE[fabric]
        base, mult = (bb, bm) if kind == "bite" else (sb, sm)
        return float(max(base, int(mult * self.tailoring)))

    def add_patch(self, it, part, fabric):
        """D6: a patch over a hole closes it and gives back the hole's condition less 2, at least 1; the item's own defense at that part stays lost (D5). A patch needs no hole."""
        full = it["full"]
        if part in it["patches"]:
            return False
        if part in it["holes"]:
            it["holes"].discard(part)
            it["lost"].add(part)
            it["cond"] = min(condition_max(full), it["cond"] + max(1, condition_loss_per_hole(full) - 2))
        it["patches"][part] = fabric
        return True

    def item_part_defense(self, it, part, kind):
        full = it["full"]
        if it["cond"] <= 0:
            return 0.0                                       # D4: a broken item protects nothing
        own = 0.0 if (part in it["holes"] or part in it["lost"]) else item_defense(full, part, kind)       # D5
        patch = self.patch_value(it["patches"][part], kind) if part in it["patches"] else 0.0
        return own + patch

    def defense(self, part, kind):
        """D3: the layers add up, at most 100."""
        return min(100.0, sum(self.item_part_defense(it, part, kind) for it in self.items))


def parse_parts(text):
    """'6:10,7:10' to {6: 10.0, 7: 10.0}."""
    return {int(a): float(b) for a, b in (e.split(":") for e in text.split(",") if e)}


# C1: the condition an item loses to one hole: its maximum condition shared over the parts it covers, at least 1
def condition_loss_per_hole(full):
    return max(1, condition_max(full) // len(covered_parts(full)))


# C3: chance that a hit that does not wound (or a hole call) damages a protecting item; d is the defense in percent used for the roll
HOLE_RELIEF = 0.65             # a defense of d percent lowers the chance by 0.65 d percent (measured on 15 items, 60,000 calls)


def chance_damage_after_block(d):
    return 1.0 - HOLE_RELIEF * d / 100.0


def condition_lower_chance(full):
    return int(num(full, "conditionlowerchanceonein", 10))


# T7 (calendar-climate): insulation and wind resistance of one node from the worn items that cover it
def true_insulation(x):
    return 2 * x + 0.5 * x ** 3


def true_wind(y):
    return y + 0.5 * y * y


def node_values(outfit, node, wet_of=lambda it: 0.0):
    """(insulation, wind resistance, clothing wetness) of thermal node `node` (= body part index 0 to 16) from the outfit; a holed item gives only its 0.05."""
    ins = wind = wet = 0.0
    count = 0
    for it in outfit.items:
        full = it["full"]
        if node not in covered_parts(full) or (num(full, "insulation") <= 0 and num(full, "windresistance") <= 0):
            continue
        count += 1
        w = wet_of(it)
        cond = it["cond"] / condition_max(full)
        if node not in it["holes"]:
            ins += true_insulation(num(full, "insulation")) * (1 - 0.75 * w) * (0.5 + 0.5 * cond)
            wind += true_wind(num(full, "windresistance")) * (1 - 0.45 * w) * (0.5 + 0.5 * cond)
        ins += 0.05
        wind += 0.05
        wet += w
    return ins, wind, (wet / count if count else 0.0)


# W3: wetting by rain, per update, at the raw update multiplier m (measured at 1, 2, 4.5, 9; the day length does not matter)
SKIN_PARTS = 17
RAIN_BODY = 0.0135           # body wetness gained per update per unit of rain per unit of m by a bare body
RAIN_ITEM = 0.015            # item wetness gained per update per unit of rain per unit of m by an item with water resistance 0 and no back
DRY_BASE = 0.066437          # T-shirt drying per update at 5 degrees or colder (W5)
DRY_SLOPE = 0.0036           # more per degree above 5 up to about 30


def Outfit_covered(full):
    return covered_parts(full) if full else set()


def body_wet_rate(rain, m, covered):
    """Skin wetness gained per update: the bare rate times the share of the 17 body parts that nothing covers (the back is not a part of the skin)."""
    parts = {p for p in covered if p < SKIN_PARTS}
    return RAIN_BODY * rain * m * (SKIN_PARTS - len(parts)) / SKIN_PARTS


def item_wet_rate(full, rain, m, water_resistance=None):
    """R1: an item's wetness gained per update in rain: 0.015 x m x rain x (1 - water resistance) x (covered parts other than the back) / (covered parts)."""
    cov = covered_parts(full)
    if not cov:
        return 0.0
    wr = num(full, "waterresistance") if water_resistance is None else water_resistance
    skin = len([p for p in cov if p < SKIN_PARTS])
    return RAIN_ITEM * rain * m * (1 - wr) * skin / len(cov)


def dry_rate_shirt(temp):
    return DRY_BASE + DRY_SLOPE * max(0.0, temp - 5.0)


# F1: chance to fall. Before the block roll of a wound, an item with a ChanceToFall above 0 falls off with chance ChanceToFall percent, plus 40 percent when the wound
# is at the head or the neck; a fallen item protects nothing and is not worn down. (measured: sweep 0 to 100 on a hockey helmet, 5 items, 8 parts)
FALL_HEAD_BONUS = 0.40
HEAD, NECK_PART = 8, 9


def fall_chance(ctf, part):
    if ctf <= 0:
        return 0.0
    return min(1.0, ctf / 100.0 + (FALL_HEAD_BONUS if part in (HEAD, NECK_PART) else 0.0))


def chance_to_fall(full):
    return num(full, "chancetofall")
