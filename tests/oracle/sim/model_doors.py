"""Model of the rules of spec/sim/doors-windows.md (written from the spec's rules only). Used by check_doors_containers.py against the golden runs of
tests/oracle/doors_containers/ and tests/sim/cases/doors_containers/. Tile data (flags and properties of a sprite) is read from the local survey."""
from simcheck import f32

# ---- constants (spec rule in brackets), every one measured by the oracle
STRENGTH = (1, 1, 1.1, 1.14, 1.18, 1.22, 1.26, 1.3, 1.34, 1.4, 1.5)    # B1: multiplier by Carpentry (planks) or Welding/Carpentry (metal), level 0..10
HEALTH_PER_CONDITION = 100            # B1: a plank of condition c adds c * 100 (before the skill multiplier)
PLANK_MAX_HEALTH = 1000               # B1
METAL_BASE_HEALTH = 5000              # B2: sheet and bars alike, before the multiplier
METAL_MAX_HEALTH = 5000               # B2
BARS_MAX_HEALTH = 3000                # B2
EMPTY_MAX_HEALTH = 5000               # B2: a barricade with nothing on it
MAX_PLANKS = 4                        # B1
LIGHT_PER_PLANK = 0.15                # B1: light transmission 1 - 0.15 per plank
PLANKS_THAT_BLOCK_SIGHT = 3           # B1
DOOR_HEALTH = 500                     # D2
GATE_HEALTH = 100                     # D2
FORCE_LOCKED_HEALTH = 2000            # D2
GATE_SOUNDS = {"FarmGate", "MetalGate", "MetalPoleGate", "MetalPoleGateDouble", "MetalPoleGateSmall", "WoodGate", "WoodGateSmall"}    # D2
WINDOW_HEALTH = 50                    # W2


def strength(level):
    return STRENGTH[max(0, min(10, level))]


def metal_level(carpentry, welding):
    """B2: the metal barricade strength follows Welding when that is 2 or more, else Carpentry."""
    return welding if welding >= 2 else carpentry


class Barricade:
    """B1 to B4: what a barricade on a door or window holds and its health."""

    def __init__(self):
        self.plank_health = []
        self.metal = False
        self.bars = False
        self.hp = 0

    @property
    def planks(self):
        return len(self.plank_health)

    def add_plank(self, condition, carpentry):
        if self.metal or self.bars or self.planks >= MAX_PLANKS:
            return
        self.plank_health.append(int(f32(f32(condition * HEALTH_PER_CONDITION) * f32(strength(carpentry)))))
        self.hp = sum(self.plank_health) // self.planks

    def add_metal(self, carpentry, welding):
        if self.planks or self.metal:
            return
        self.metal = True
        self.hp = int(f32(METAL_BASE_HEALTH * f32(strength(metal_level(carpentry, welding)))))

    def add_bars(self, carpentry, welding):
        if self.planks or self.metal or self.bars:
            return
        self.bars = True
        self.hp = int(f32(METAL_BASE_HEALTH * f32(strength(metal_level(carpentry, welding)))))

    def remove_plank(self):
        if self.plank_health:
            self.plank_health.pop()
            self.hp = sum(self.plank_health) // self.planks if self.planks else 0

    @property
    def max_hp(self):
        if self.planks:
            return PLANK_MAX_HEALTH
        if self.metal:
            return METAL_MAX_HEALTH
        if self.bars:
            return BARS_MAX_HEALTH
        return EMPTY_MAX_HEALTH

    @property
    def light(self):
        if self.metal:
            return 0.0
        return f32(1 - f32(f32(LIGHT_PER_PLANK) * self.planks))

    @property
    def blocks_sight(self):
        return self.metal or self.planks >= PLANKS_THAT_BLOCK_SIGHT

    @property
    def can_add_plank(self):
        return not (self.metal or self.bars) and self.planks < MAX_PLANKS

    def reads(self):
        """The reads of the cases' barricade_reads: health, max health, planks, metal, bars, blocks sight, light, can add plank."""
        return [self.hp, self.max_hp, self.planks, self.metal, self.bars, self.blocks_sight, self.light, self.can_add_plank]

    @property
    def present(self):
        """Whether the door or window reports itself barricaded: the barricade object stays on the square while it holds anything."""
        return self.planks > 0 or self.metal or self.bars


def barricade_allowed(props):
    """D2: a barricade can be put on a door unless the sprite is a garage door or a double door."""
    return not ("GarageDoor" in props or "DoubleDoor" in props)


def door_health(props, flags):
    """D2: health of a door sprite from its tile data."""
    if "forceLocked" in props or "forceLocked" in flags:
        return FORCE_LOCKED_HEALTH
    if props.get("DoorSound") in GATE_SOUNDS:
        return GATE_HEALTH
    return DOOR_HEALTH


# ---- what an edge does (D1, W1): walking, reaching, sight
def window_open(state):
    return state in ("open", "smashed", "smashed_glass_removed", "open_planks1", "open_planks4")


def window_edge(state, barricade=None):
    """W1: reads of a window's edge for a state: blocked both ways, reach both ways, sight (windows never stop it; a barricade of 3 planks or a sheet does), can climb.
    `barricade` is a Barricade or None. A barricade of any content blocks walking and climbing."""
    passable = window_open(state) and barricade is None
    sight = "Blocked" if (barricade is not None and barricade.blocks_sight) else "ClearThroughWindow"
    return {"blocked": not passable, "reach": passable, "sight": sight, "sight_ignoring_doors": sight, "climb": passable}


def door_edge(open_, barricade=None):
    """D1/D1b: a closed door or any barricade blocks walking; sight is stopped by a closed door and by a barricade that blocks sight (even on an open door);
    asked to ignore doors, only the barricade stops it."""
    blocked = (not open_) or barricade is not None
    barred_sight = barricade is not None and barricade.blocks_sight
    sight = "Blocked" if (barred_sight or not open_) else "Clear"
    return {"blocked": blocked, "reach": not blocked, "sight": sight, "sight_ignoring_doors": "Blocked" if barred_sight else "Clear"}


# ---- locks of a fresh door or window (D3): drawn at random when the object is made; brackets that the measured proportions must lie inside
LOCK_CHANCE_LOW, LOCK_CHANCE_HIGH = 0.64, 0.75
KEY_LOCK_CHANCE_LOW, KEY_LOCK_CHANCE_HIGH = 0.18, 0.28
WINDOW_LOCK_CHANCE_LOW, WINDOW_LOCK_CHANCE_HIGH = 0.57, 0.81      # W3: 277 of 400 windows on a square

# ---- hitting (D7): a weapon hit on a door does the weapon's door damage, four times that with a chance; on a barricade five times the door damage to the plank hit
CRITICAL_FACTOR = 4                         # D7: the rare big hit on a door
CRITICAL_CHANCE_LOW, CRITICAL_CHANCE_HIGH = 0.04, 0.14     # D7: 85 of 950 hits (0.0895), five-sigma bracket
BARRICADE_HIT_FACTOR = 5                    # D7: a hit on a barricade takes five times the weapon's door damage from one plank


def barricade_hits(door_damage, planks=4, plank_health=1000, hits=60):
    """D7: health and planks of a barricade of equal planks after each weapon hit: the last plank takes the damage; one at zero or less is removed; the health is the average, whole."""
    stack = [plank_health] * planks
    out = []
    for _ in range(hits):
        if not stack:
            break
        stack[-1] -= BARRICADE_HIT_FACTOR * door_damage
        if stack[-1] <= 0:
            stack.pop()
        out.append((sum(stack) // len(stack) if stack else 0, len(stack)))
    return out
