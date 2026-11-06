"""Model of the fluid container rules (L) of spec/sim/items-containers.md. Fluid definitions (categories, blend lists, colour
names) are read from the install's fluid scripts (class A); colours from spec/data/fluid-colors.tsv."""
import re
from simcheck import f32, ROOT
import json

INSTALL = ROOT / ".local" / "oracle-install" / "media" / "scripts" / "generated"
MAX_FLUIDS = 8
MIN_CAPACITY = f32(0.05)
EPS_EMPTY, EPS_FULL, SNAP = f32(1.0e-4), f32(1.0e-4), f32(0.001)


def blocks(text):
    """Top-level `name { ... }` blocks of a script text as (header words, inner text)."""
    out, i = [], 0
    while True:
        j = text.find("{", i)
        if j < 0:
            return out
        depth, k = 1, j + 1
        while depth and k < len(text):
            depth += (text[k] == "{") - (text[k] == "}")
            k += 1
        out.append((text[i:j].split(), text[j + 1:k - 1]))
        i = k


def words(inner):
    return [w.strip() for w in inner.replace("\n", " ").split(",") if w.strip() and "=" not in w]


class Filter:
    def __init__(self, inner):
        self.whitelist = True
        self.fluids, self.categories = set(), set()
        for head, body in blocks(inner):
            if head and head[-1].lower() == "fluids":
                self.fluids = set(words(body))
            elif head and head[-1].lower() == "categories":
                self.categories = set(words(body))
        m = re.search(r"whitelist\s*=\s*(\w+)", inner)
        self.whitelist = (m.group(1).lower() == "true") if m else True

    def allows(self, fluid):
        type_match = not self.fluids or fluid.name in self.fluids
        category_match = not self.categories or bool(self.categories & fluid.categories)
        match = type_match and category_match
        return match if self.whitelist else not match


class Fluid:
    registry = {}

    def __init__(self, name, inner, colors):
        self.name, self.categories, self.white, self.black, self.color = name, set(), None, None, (0.0, 0.0, 1.0)
        for head, body in blocks(inner):
            kind = head[-1].lower() if head else ""
            if kind == "categories": self.categories = set(words(body))
            elif kind == "blendwhitelist": self.white = Filter(body)
            elif kind == "blendblacklist": self.black = Filter(body)
        m = re.search(r"ColorReference\s*=\s*(\w+)", inner)
        if m:
            self.color = colors[m.group(1)]

    def can_blend(self, other):
        return other is self or ((self.white is None or self.white.allows(other)) and (self.black is None or self.black.allows(other)))

    @classmethod
    def load(cls):
        if cls.registry:
            return
        colors = {}
        for line in (ROOT / "spec" / "data" / "fluid-colors.tsv").read_text().splitlines():
            if line.startswith("#") or line.startswith("name\t"):
                continue
            name, text = line.split("\t")
            colors[name] = tuple(f32(float(x)) for x in re.search(r"\(([\d.,]+)\)", text).group(1).split(",")[:3])
        for path in sorted(INSTALL.glob("fluids*.txt")):
            for mhead, minner in blocks(path.read_text()):
                for head, inner in (blocks(minner) if mhead and mhead[0] == "module" else [(mhead, minner)]):
                    if len(head) >= 2 and head[-2] == "fluid":
                        cls.registry[head[-1]] = cls(head[-1], inner, colors)


class Instance:
    def __init__(self, fluid): self.fluid, self.amount, self.pct = fluid, 0.0, 0.0


class Color:
    def __init__(self, r, g, b): self.r, self.g, self.b = r, g, b
    def getR(self): return self.r
    def getG(self): return self.g
    def getB(self): return self.b


class FluidContainer:
    def __init__(self):
        self.capacity, self.fluids, self.invalid, self.cache = f32(1.0), [], True, 0.0
        self.color = (f32(1.0), f32(1.0), f32(1.0))
    def setCapacity(self, c):
        old = self.capacity
        self.capacity = f32(max(c, MIN_CAPACITY))
        if self.getAmount() > self.capacity:
            for inst in reversed(list(self.fluids)):
                ratio = f32(inst.amount / old)
                inst.amount = f32(self.capacity * ratio)
                self._drop_if_empty(inst)
        self.invalid = True
    def getCapacity(self): return self.capacity
    def _drop_if_empty(self, inst):
        if abs(inst.amount) <= EPS_EMPTY:      # equal to zero within 1e-4
            self.fluids.remove(inst)
    def _recalc(self, force=False):
        if not (self.invalid or force):
            return
        total = 0.0
        for inst in reversed(self.fluids):
            total = f32(total + inst.amount)
        self.cache = total
        r = g = b = 0.0
        if total > 0:
            for inst in self.fluids:
                inst.pct = f32(inst.amount / total)
                c = inst.fluid.color
                r, g, b = f32(r + f32(c[0] * inst.pct)), f32(g + f32(c[1] * inst.pct)), f32(b + f32(c[2] * inst.pct))
        if total > 0:
            self.color = (r, g, b)
        if f32(self.capacity - self.cache) < SNAP:
            self.cache = self.capacity
        self.invalid = False
    def getAmount(self): self._recalc(); return self.cache
    def isEmpty(self): return self.getAmount() == 0.0
    def isFull(self): return abs(f32(self.getAmount() - self.capacity)) <= EPS_FULL
    def getFreeCapacity(self):
        free = f32(self.capacity - self.getAmount())
        return 0.0 if abs(free) <= EPS_FULL else free
    def _find(self, fluid):
        return next((i for i in self.fluids if i.fluid is fluid), None)
    def contains(self, fluid): return self._find(fluid) is not None
    def canAddFluid(self, fluid):
        if not (len(self.fluids) < MAX_FLUIDS or self.contains(fluid)):
            return False
        return all(i.fluid.can_blend(fluid) and fluid.can_blend(i.fluid) for i in self.fluids)
    def addFluid(self, fluid, amount):
        add = f32(max(0.0, amount))
        if add > 0 and not self.isFull() and self.canAddFluid(fluid):
            add = f32(min(add, f32(self.capacity - self.getAmount())))
            inst = self._find(fluid)
            if inst is None:
                inst = Instance(fluid)
                self.fluids.append(inst)
            inst.amount = f32(inst.amount + add)
            self.invalid = True
    def removeFluid(self, remove):
        remove = f32(max(0.0, remove))
        if remove > 0 and not self.isEmpty():
            remove = f32(min(remove, self.getAmount()))
            for inst in reversed(list(self.fluids)):
                part = f32(remove * inst.pct)
                inst.amount = f32(inst.amount - part)
                self._drop_if_empty(inst)
            self.invalid = True
    def getSpecificFluidAmount(self, fluid):
        if self.isEmpty():
            return 0.0
        inst = self._find(fluid)
        return inst.amount if inst else 0.0
    def _primary(self):
        if self.isEmpty():
            return None
        best = self.fluids[0]
        for inst in self.fluids:
            if inst.amount > best.amount:
                best = inst
        return best
    def getPrimaryFluid(self):
        p = self._primary()
        return p.fluid.name if p else None
    def getPrimaryFluidAmount(self):
        p = self._primary()
        return p.amount if p else 0.0
    def isMixture(self): return len(self.fluids) > 1
    def getRatioForFluid(self, fluid):
        inst = self._find(fluid)
        return inst.pct if inst else 0.0
    def getColor(self): self._recalc(); return Color(*self.color)


def can_transfer(src, dst):
    if src is None or dst is None or src is dst:
        return False
    if src.isEmpty() or dst.isFull():
        return False
    equal = 0
    for inst in src.fluids:
        if not dst.canAddFluid(inst.fluid):
            return False
        if dst.contains(inst.fluid):
            equal += 1
    return equal + len(src.fluids) - equal + len(dst.fluids) - equal <= MAX_FLUIDS


def transfer(src, dst, amount):
    if can_transfer(src, dst):
        t = f32(min(amount, src.getAmount()))
        t = f32(min(t, f32(dst.getCapacity() - dst.getAmount())))
        for inst in reversed(list(src.fluids)):
            part = f32(t * inst.pct)
            dst.addFluid(inst.fluid, part)
            inst.amount = f32(inst.amount - part)
            src._drop_if_empty(inst)
        src._recalc(True)
        dst._recalc(True)
