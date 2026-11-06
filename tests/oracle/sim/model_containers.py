"""Model of the container and moveable rules of spec/sim/containers-moveables.md (written from the spec's rules only). Used by check_doors_containers.py against the golden
runs dc_cases, dc_s5 of tests/oracle/doors_containers/. Tile data (properties of a sprite) is read from the local survey."""

# ---- constants (spec rule in brackets), every one measured by the oracle
DEFAULT_CAPACITY = 50          # C1: a map container whose tile has no ContainerCapacity holds 50
WEIGHT_PER_PICKUP_UNIT = 0.1   # M1: a moveable weighs PickUpWeight / 10
DEFAULT_MOVEABLE_WEIGHT = 1    # M1: a moveable sprite without PickUpWeight weighs 1
NO_CONTAINER_TYPES_PREFIX = "fruitbush"    # C1: vegetation containers make no container object


def container_count(props):
    """C1/C3: how many containers a map object made from this sprite has (0, 1, or 2 with a freezer compartment)."""
    ctype = props.get("container")
    if ctype is None or ctype.startswith(NO_CONTAINER_TYPES_PREFIX):
        return 0
    return 2 if "Freezer" in props else 1


def container(props):
    """C1/C2: the first container of an object made from a sprite: type, capacity, fridge flag, freezer flag, weight reduction, four sounds."""
    cap = int(props["ContainerCapacity"]) if "ContainerCapacity" in props else DEFAULT_CAPACITY
    fridge = "IsFridge" in props or props.get("container") == "fridge"
    return {"type": props.get("container"), "cap": cap, "fridge": fridge, "freezer": False, "reduction": 0,
            "put": props.get("ContainerPutSound"), "take": props.get("ContainerTakeSound"), "open": props.get("ContainerOpenSound"), "close": props.get("ContainerCloseSound")}


def freezer(props):
    """C3: the second container of a fridge with a freezer compartment."""
    return {"type": "freezer", "cap": int(props["FreezerCapacity"]), "fridge": False, "freezer": True, "position": props.get("FreezerPosition")}


def moveable_weight(props):
    """M1: the weight of the item a moveable sprite becomes."""
    pw = props.get("PickUpWeight")
    return int(pw) * WEIGHT_PER_PICKUP_UNIT if pw else DEFAULT_MOVEABLE_WEIGHT
