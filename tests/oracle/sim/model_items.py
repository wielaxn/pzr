"""Model of spec/sim/items-containers.md: weights, capacity and room, written from the spec's rules only (no engine code).
It mirrors the Lua API calls the case steps make, with 32-bit float arithmetic where the game uses floats.
Script constants come from the install's item scripts (class A): Base.Nails Weight 0.05; Base.Bag_Schoolbag Weight 1,
Capacity 15, WeightReduction 70 (media/scripts/generated/items/container.txt)."""
from simcheck import f32

EQUIPPED_MULTIPLIER = f32(0.3)       # media/lua/shared/defines.lua EquippedOrWornEncumbranceMultiplier
HOTBAR_MULTIPLIER = f32(0.7)
CONTAINER_CAP_FREE, CONTAINER_CAP_IN_ITEM, ITEM_CONTAINER_LIMIT = 100, 50, 50
PLAYER_MAX_WEIGHT = 8
PLAYER_INVENTORY_CAPACITY = 50
DRAINABLE_TYPES = ("Base.Candle", "Base.Matches", "Base.Lighter", "Base.AlcoholWipes")
KEEP_ON_DEPLETE = ("Base.Lighter",)          # script key KeepOnDeplete = true
CONDITION_TYPES = ("Base.Axe", "Base.Hammer", "Base.Pan")
FOOD_TYPES = ("Base.Apple", "Base.Steak", "Base.CandiedApple", "Base.Acorn", "Base.RemouladeFull", "Base.Bread", "Base.TinnedBeans")
SCRIPT = {
    "Base.Nails": {"weight": f32(0.05), "category": "Item"},
    "Base.Key1": {"weight": f32(0.05), "category": "Key"},
    "Base.Apple": {"weight": 0.0, "category": "Food"},       # a food: never reaches its weight in these cases
    "Base.Bag_Schoolbag": {"weight": 1.0, "capacity": 15, "reduction": 70},
    "Base.Tote": {"weight": 0.5, "capacity": 6, "reduction": 50, "max_item_size": 2.0},
    "Base.Toolbox": {"weight": 2.0, "capacity": 8, "reduction": 50, "max_item_size": 2.0},
    "Base.KeyRing": {"weight": f32(0.05), "capacity": 1, "reduction": 85, "accept": "KeyRing"},   # accept function: item category is Key
}


def java_int(x):
    return int(x)       # truncation toward zero, like a Java cast


def fpc(val):
    """Rounding of a weight sum to hundredths before a room test (rule R0)."""
    tmp = f32(val * f32(100.0))
    t = java_int(tmp)
    return f32(java_int(f32(tmp + 1.0) if f32(tmp - t) >= f32(0.5) else tmp) / f32(100.0))


class Item:
    def __init__(self, full):
        s = SCRIPT[full]
        self.full, self.actual = full, f32(s["weight"])
        self.script = s
        self.category = s.get("category", "Container" if "capacity" in s else "Item")
        self.weight = f32(s["weight"])
        self.container = None
        self.is_bag = "capacity" in s
        if self.is_bag:
            self.capacity, self.reduction = s["capacity"], s["reduction"]
            self.inner = Container(self)
            self.inner.capacity = s["capacity"]

    def __getattr__(self, name):
        """Condition methods (rules K) for bags; anything else is a missing method."""
        if name.startswith(("get", "set", "is")) and "full" in self.__dict__ and self.full in ("Base.Bag_Schoolbag",):
            import model_wear
            self.__dict__["cond"] = self.__dict__.get("cond") or model_wear.Condition(self.full)
            return getattr(self.__dict__["cond"], name)
        raise AttributeError(name)

    # weights (W rules)
    def setActualWeight(self, w): self.actual = f32(max(w, 0.0))
    def getActualWeight(self): return self.actual
    def getWeight(self): return max(self.weight, 0.0)
    def getContentsWeight(self): return self.inner.getContentsWeight() if self.is_bag else 0.0
    def getUnequippedWeight(self): return f32(self.getActualWeight() + self.getContentsWeight())
    def getEquippedWeight(self):
        if self.is_bag:
            factor = f32(1.0 - f32(self.reduction / f32(100.0))) if self.reduction > 0 else 1.0
            return f32(f32(self.getActualWeight() * EQUIPPED_MULTIPLIER) + f32(self.getContentsWeight() * factor))
        return f32(self.getUnequippedWeight() * EQUIPPED_MULTIPLIER)
    def getHotbarEquippedWeight(self): return f32(self.getUnequippedWeight() * HOTBAR_MULTIPLIER)
    def getInventoryWeight(self):
        total = 0.0
        for it in self.inner.items:
            total = f32(total + (it.getEquippedWeight() if self.container_equipped() else it.getUnequippedWeight()))
        return total
    def container_equipped(self):
        return self.container is not None and self.container.owner is not None and self.container.owner.is_equipped(self)

    # bag capacity (C rules)
    def setCapacity(self, c): self.capacity = c; self.inner.capacity = c
    def getCapacity(self):
        c = self.inner.getCapacity()
        return java_int(f32(50.0 - self.actual)) if c > f32(50.0 - self.actual) else c
    def getEffectiveCapacity(self, chr):
        c = self.inner.getEffectiveCapacity(chr)
        return java_int(f32(50.0 - self.actual)) if c > f32(50.0 - self.actual) else c
    def setWeightReduction(self, r): self.reduction = max(0, min(100, r)); self.inner.reduction = self.reduction
    def getWeightReduction(self): return self.reduction
    def getInventory(self): return self.inner
    def getMaxItemSize(self): return f32(self.script.get("max_item_size", 0.0))
    def getCategory(self): return self.category


class Container:
    def __init__(self, containing_item=None, owner=None):
        self.items, self.capacity, self.reduction, self.type = [], 0, 0, "none"
        self.containing_item, self.owner = containing_item, owner     # owner: the player whose inventory this is

    def setType(self, t): self.type = t
    def isFridge(self): return self.type == "fridge"
    def isFreezer(self): return self.type == "freezer"
    def setCapacity(self, c): self.capacity = c
    def getCapacity(self):
        return min(self.capacity, CONTAINER_CAP_IN_ITEM if self.containing_item is not None else CONTAINER_CAP_FREE)
    def getEffectiveCapacity(self, chr):
        cap = self.getCapacity()
        if chr is not None and self.owner is None:
            if chr.has("ORGANIZED"):
                return java_int(max(f32(cap * f32(1.3)), cap + 1))
            if chr.has("DISORGANIZED"):
                return java_int(max(f32(cap * f32(0.7)), 1.0))
        return cap
    def setWeightReduction(self, r): self.reduction = max(0, min(100, r))
    def getWeightReduction(self): return self.reduction
    def AddItem(self, item): self.items.append(item); item.container = self; return item
    def getItems(self): return List(self.items)
    def getContentsWeight(self):
        total = 0.0
        for it in self.items:
            total = f32(total + it.getUnequippedWeight())
        return total
    def getCapacityWeight(self):
        return self.owner.getInventoryWeight() if self.owner is not None else self.getContentsWeight()
    def getMaxWeight(self): return float(PLAYER_MAX_WEIGHT) if self.owner is not None else float(self.getCapacity())
    def isItemAllowed(self, item):
        accept = self.containing_item.script.get("accept") if self.containing_item is not None else None
        return accept != "KeyRing" or item.category == "Key"
    def hasRoomFor(self, chr, item_or_weight):
        if isinstance(item_or_weight, Item) and not self.isItemAllowed(item_or_weight):
            return False
        w = item_or_weight.getUnequippedWeight() if isinstance(item_or_weight, Item) else f32(item_or_weight)
        if self.containing_item is not None and self.containing_item.getMaxItemSize() > 0 and w > self.containing_item.getMaxItemSize():
            return False
        held = self.containing_item is not None and self.containing_item.container is not None and self.containing_item.container.owner is not None \
            and self.containing_item.container.owner.is_held(self.containing_item)
        if isinstance(item_or_weight, Item) and held:
            outer = self.containing_item.container.owner.inventory
            if item_or_weight not in outer.items:
                if not (chr is not None and f32(fpc(outer.getCapacityWeight()) + w) <= outer.getEffectiveCapacity(chr)):
                    return False
        return f32(fpc(self.getCapacityWeight()) + w) <= self.getEffectiveCapacity(chr)
    def getFreeCapacity(self, chr):
        return max(f32(self.getEffectiveCapacity(chr) - fpc(self.getCapacityWeight())), 0.0)
    def isFull(self, chr): return self.getFreeCapacity(chr) <= 0.0


class List:
    def __init__(self, xs): self.xs = xs
    def size(self): return len(self.xs)


class Traits:
    def __init__(self): self.on = set()
    def add(self, t): self.on.add(t)


class Player:
    def __init__(self):
        self.traits, self.primary, self.secondary, self.worn = Traits(), None, None, []
        self.inventory = Container(owner=self)
        self.inventory.capacity = PLAYER_INVENTORY_CAPACITY
    def has(self, t): return t in self.traits.on
    def getCharacterTraits(self): return self.traits
    def getInventory(self): return self.inventory
    def is_held(self, it): return it is self.primary or it is self.secondary
    def is_equipped(self, it): return self.is_held(it) or it in self.worn
    def setPrimaryHandItem(self, it): self.primary = it
    def setSecondaryHandItem(self, it): self.secondary = it
    def setClothingItem_Back(self, it): self.worn = [it]
    def getMaxWeight(self): return PLAYER_MAX_WEIGHT
    def getInventoryWeight(self):
        total = 0.0
        for it in self.inventory.items:
            total = f32(total + (it.getEquippedWeight() if self.is_equipped(it) else it.getUnequippedWeight()))
        return total
    def isOverEncumbered(self): return f32(self.inventory.getCapacityWeight() / f32(PLAYER_MAX_WEIGHT)) > 1.0


class Globals:
    def instanceItem(self, full):
        if full in DRAINABLE_TYPES:
            import model_wear
            return model_wear.Drainable(full, keep=full in KEEP_ON_DEPLETE)
        if full in CONDITION_TYPES:
            import model_wear
            return model_wear.ConditionItem(full)
        import model_food
        if full in FOOD_TYPES or model_food.is_food(full):
            return model_food.Food(full)
        return Item(full)


class Statics:
    def __init__(self, name): self.name = name
    def new(self): return Container()
    def CreateContainer(self):
        import model_fluids
        return model_fluids.FluidContainer()
    def Get(self, name):
        import model_fluids
        model_fluids.Fluid.load()
        return model_fluids.Fluid.registry[name]
    def CanTransfer(self, a, b):
        import model_fluids
        return model_fluids.can_transfer(a, b)
    def Transfer(self, a, b, amount):
        import model_fluids
        return model_fluids.transfer(a, b, amount)


def run_model(case, result=None):
    """Execute the case's steps on the model; return the reads."""
    player = Player()
    named = {"player": player, "inventory": player.inventory}
    reads = []
    setup = case.get("setup", {})
    import model_food
    model_food.Clock.set(setup.get("time", {}))
    sandbox = setup.get("sandbox", {})
    rot_speed = model_food.ROT_SPEED[sandbox.get("FoodRotSpeed", 3)]
    fridge_factor = model_food.FRIDGE_FACTOR[sandbox.get("FridgeFactor", 3)]
    shut_modifier = sandbox.get("ElecShutModifier", 14)       # option default measured: 14

    def arg(a):
        if isinstance(a, dict):
            if "ref" in a: return named[a["ref"]]
            if "enum" in a: return a["enum"].split(".")[1]
            if a.get("null"): return None
        return a
    for s in case["steps"]:
        if s["op"] == "set_clock":
            model_food.Clock.set(s["time"])
            continue
        if s["op"] != "call":
            raise NotImplementedError(s["op"])
        args = [arg(a) for a in s.get("args", [])]
        on = s["on"]
        if on == "@":
            res = getattr(Globals(), s["fn"])(*args)
        elif on.startswith("@"):
            res = getattr(Statics(on[1:]), s["fn"])(*args)
        else:
            target = named[on]
            res = target.updateAge(rot_speed, fridge_factor, shut_modifier) if s["fn"] == "updateAge" else getattr(target, s["fn"])(*args)
        if s.get("as"): named[s["as"]] = res
        if s.get("read"): reads.append(res)
    return reads
