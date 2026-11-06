"""Model of the drainable (D) and condition (K) rules of spec/sim/items-containers.md. Script values from the golden item dump."""
import math
from simcheck import f32
import model_items
from model_food import script


def java_round(x):
    return int(math.floor(x + 0.5))      # Math.round on a float: half up


class Condition:
    """Condition and wear of an item (rules K)."""
    def __init__(self, full):
        s = script(full)
        self.max = int(s["getConditionMax"])
        self.condition = self.max
        self.lower_chance = int(s["getConditionLowerChance"])
    def setCondition(self, c): self.condition = max(0, min(int(c), self.max))
    def getCondition(self): return self.condition
    def setConditionMax(self, m): self.max = int(m)
    def getConditionMax(self): return self.max
    def isBroken(self): return self.condition <= 0
    def getConditionLowerChance(self): return self.lower_chance


class ConditionItem(model_items.Item):
    """A non-food, non-bag item that has a condition: the Item of the container model plus K rules."""
    def __init__(self, full):
        s = script(full)
        self.cond = Condition(full)
        self.full, self.script, self.category, self.container, self.is_bag = full, {}, "Item", None, False
        self.actual = self.weight = f32(s["getActualWeight"])
    def __getattr__(self, name):
        if name == "cond":
            raise AttributeError(name)
        return getattr(self.cond, name)


class Drainable(model_items.Item):
    def __init__(self, full, keep):
        s = script(full)
        self.full, self.script, self.category, self.container, self.is_bag = full, {}, "Item", None, False
        self.script_weight, self.empty = f32(s["getActualWeight"]), f32(s["getWeightEmpty"])
        self.use_delta, self.keep = f32(s["getUseDelta"]), keep
        self.uses = int(math.floor(f32(1.0 / self.use_delta)))
        self.weight = self.script_weight
        self._update_weight()
    def _update_weight(self):
        if self.empty != 0:
            self.actual = f32(f32(f32(self.script_weight - self.empty) * self.getCurrentUsesFloat()) + self.empty)
        else:
            self.actual = self.script_weight
    def getMaxUses(self): return int(math.floor(f32(1.0 / self.use_delta)))
    def getCurrentUses(self): return self.uses
    def getUseDelta(self): return self.use_delta
    def getCurrentUsesFloat(self): return f32(self.uses * self.use_delta)
    def setCurrentUses(self, n): self.uses = int(n); self._update_weight()
    def setCurrentUsesFloat(self, x):
        x = f32(min(max(x, 0.0), 1.0))
        self.uses = java_round(f32(x / self.use_delta))
        self._update_weight()
    def Use(self):
        self.uses -= 1
        if self.uses <= 0:
            if self.keep:
                return
            if self.container is not None:
                self.container.items.remove(self)
                self.container = None
        self._update_weight()
