"""Model of the food rules (F) of spec/sim/items-containers.md. Script values come from the golden item dump (class B)
and the install's food scripts (class A: BadCold/GoodHot/IsCookable flags)."""
import glob, json
from pathlib import Path
from simcheck import f32, GOLDEN, ROOT
import model_items
from model_items import java_int

FRIDGE_FACTOR = {1: 0.4, 2: 0.3, 3: 0.2, 4: 0.1, 5: 0.03, 6: 0.0}       # sandbox FridgeFactor option
ROT_SPEED = {1: 1.7, 2: 1.4, 3: 1.0, 4: 0.7, 5: 0.4}        # sandbox FoodRotSpeed -> days of age per day (default option 3)
REPLACE_ON_USE_EMPTY_WEIGHT = {"Base.RemouladeFull": 0.1}      # weight of the item ReplaceOnUse names (Base.RemouladeEmpty, normal.txt)
_script = {}
_flags = {}


def script_flags(full):
    """BadCold, GoodHot and IsCookable of a food as the install's item scripts write them (class A data, read through the reference reader)."""
    if not _flags:
        import sys
        sys.path.insert(0, str(ROOT / "tools" / "oracle"))
        import pzscript
        for name, block in pzscript.item_definitions(str(ROOT / ".local" / "oracle-install" / "media" / "scripts")).items():
            m = pzscript.merged_entries(block)
            _flags[name] = {"bad_cold": m.get("badcold", "").lower() == "true", "good_hot": m.get("goodhot", "").lower() == "true", "cookable": m.get("iscookable", "").lower() == "true"}
    return _flags.get(full, {})


def script(full):
    if not _script:
        d = sorted(glob.glob(str(ROOT / ".local" / "golden" / "items_dump" / "2026*")))[-1]
        for line in open(d + "/snapshots.jsonl"):
            x = json.loads(line)
            if x.get("full"):
                _script[x["full"]] = {k: float(v[2:]) for k, v in x["props"].items() if isinstance(v, str) and v.startswith("n:")}
    return _script[full]


_food_names = set()


def is_food(full):
    """True for every item of script type base:food (the golden item dump lists them)."""
    if not _food_names:
        d = sorted(glob.glob(str(ROOT / ".local" / "golden" / "items_dump" / "2026*")))[-1]
        for line in open(d + "/snapshots.jsonl"):
            x = json.loads(line)
            if x.get("kind") == "item" and x["props"].get("getItemType") == "o:base:food":
                _food_names.add(x["full"])
    return full in _food_names


class Clock:
    age = 0.0
    @staticmethod
    def set(time):
        nights, hour = time.get("nights", 0), time.get("hour", 9.0)
        Clock.age = float(f32(24.0 * nights + (hour - 7.0 if hour >= 7.0 else hour + 17.0)))


class Food(model_items.Item):
    def __init__(self, full):
        s = script(full)
        self.full, self.script, self.category, self.container = full, {}, "Food", None
        self.is_bag = False
        self.actual = self.weight = f32(s["getActualWeight"])
        self.s = s
        self.flags = script_flags(full)
        self.hung, self.thirst = f32(s["getHungerChange"] / f32(100.0)), f32(s["getThirstChange"] / f32(100.0))
        self.stress, self.endurance = f32(s["getStressChange"] / f32(100.0)), f32(s["getEnduranceChange"] / f32(100.0))
        self.boredom, self.unhappy = f32(s["getBoredomChange"]), f32(s["getUnhappyChange"])
        self.off_age, self.off_age_max = f32(s["getDaysFresh"]), f32(s["getDaysTotallyRotten"])
        self.age, self.cooked, self.burnt, self.heat = 0.0, False, False, 1.0
        self.last_aged = f32(Clock.age)
        self.rot_speed = ROT_SPEED[3]

    # state
    def setAge(self, a): self.age = f32(a)
    def getAge(self): return self.age
    def setCooked(self, v): self.cooked = bool(v)
    def setBurnt(self, v): self.burnt = bool(v)
    def isCooked(self): return self.cooked
    def isBurnt(self): return self.burnt
    def setHungChange(self, h): self.hung = f32(h)
    def getHungChange(self): return self.hung
    def isFresh(self): return self.age < self.off_age
    def isRotten(self): return self.age >= self.off_age_max
    def stale(self): return self.off_age <= self.age < self.off_age_max

    # per-state values (rules F2)
    def getHungerChange(self):
        h = self.hung
        if h == 0:
            return h
        if self.cooked:
            return f32(h * f32(1.3))
        sign = -1.0 if h < 0 else 1.0
        a = abs(h)
        if self.burnt:
            return f32(max(f32(a / f32(3.0)), f32(0.01)) * sign)
        if self.stale():
            return f32(max(f32(a / f32(1.3)), f32(0.01)) * sign)
        if self.isRotten():
            return f32(max(f32(a / f32(2.2)), f32(0.01)) * sign)
        return h
    def getThirstChange(self):
        if self.burnt: return f32(self.thirst / f32(5.0))
        return f32(self.thirst / f32(2.0)) if self.cooked else self.thirst
    def getStressChange(self):
        if self.burnt: return f32(self.stress / f32(4.0))
        if self.stale(): return f32(self.stress / f32(1.3))
        if self.isRotten(): return f32(self.stress / f32(2.0))
        return f32(self.stress * f32(1.3)) if self.cooked else self.stress
    def getEnduranceChange(self):
        if self.burnt: return f32(self.endurance / f32(3.0))
        if self.stale(): return f32(self.endurance / f32(2.0))
        return f32(self.endurance * f32(2.0)) if self.cooked else self.endurance
    def getBoredomChange(self):
        r = self.boredom
        if self.burnt: r = f32(r + f32(20.0))
        if self.stale(): r = f32(r + f32(10.0))
        if self.isRotten(): r = f32(r + f32(20.0))
        return r
    def getUnhappyChange(self):
        r = self.unhappy
        if self.burnt: r = f32(r + f32(20.0))
        if self.stale(): r = f32(r + f32(10.0))
        if self.isRotten(): r = f32(r + f32(20.0))
        cooked_cookable = self.flags.get("cookable") and self.cooked
        if self.flags.get("bad_cold") and cooked_cookable and self.heat < f32(1.3): r = f32(r + f32(2.0))
        if self.flags.get("good_hot") and cooked_cookable and self.heat > f32(1.3): r = f32(r - f32(2.0))
        return r

    # weight (rule F5): the script weight times the fraction of the food left
    def getActualWeight(self):
        used = f32(1.0)
        if self.s["getHungerChange"] < 0:
            used = f32(f32(self.hung * f32(100.0)) / f32(self.s["getHungerChange"]))
        elif self.s["getThirstChange"] < 0:
            used = f32(f32(self.thirst * f32(100.0)) / f32(self.s["getThirstChange"]))
        script_w = f32(self.s["getActualWeight"])
        if self.full in REPLACE_ON_USE_EMPTY_WEIGHT:
            empty = f32(REPLACE_ON_USE_EMPTY_WEIGHT[self.full])
            return f32(f32(f32(script_w - empty) * used) + empty)
        return f32(script_w * used)
    def getWeight(self): return self.getActualWeight() if self.full in REPLACE_ON_USE_EMPTY_WEIGHT else self.weight
    def getContentsWeight(self): return 0.0
    def getUnequippedWeight(self): return self.getActualWeight()
    def getEquippedWeight(self): return f32(self.getUnequippedWeight() * model_items.EQUIPPED_MULTIPLIER)

    # aging (rule F3): age grows by the hours since the last update times the rot speed, in days
    def updateAge(self, rot_speed, fridge_factor=None, shut_modifier=-1):
        elapsed = f32(Clock.age)
        last = elapsed if self.last_aged < 0 else min(self.last_aged, elapsed)
        if elapsed > last:
            increase = float(f32(elapsed - last))
            cont = self.container
            if cont is not None and (cont.type in ("fridge", "freezer")) and fridge_factor is not None:
                if shut_modifier > -1 and last < shut_modifier * 24:
                    with_power = f32(min(shut_modifier * 24.0, elapsed))
                    increase = float(f32(f32(with_power - last) * f32(fridge_factor)))
                    if elapsed > shut_modifier * 24:
                        increase += float(f32(elapsed - f32(shut_modifier * 24.0)))
            self.age = f32(self.age + increase * float(f32(rot_speed)) / 24.0)
            last = elapsed
        self.last_aged = last
