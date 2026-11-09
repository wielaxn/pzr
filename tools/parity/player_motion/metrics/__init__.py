"""Metric modules of the motion harness, one per kind of actor. A module defines

    KIND          the actor kind it measures ("player")
    NEEDS         the log fields it reads (so a log missing one fails clearly)
    TOLERANCE     how tolerances are made (text printed in the report)
    measure(records, script) -> {metric name: float | None}
    FLOORS        {metric name: smallest tolerance}: the resolution of the metric, never raised to make a run pass

and is listed in REGISTRY. A later kind (zombie_walk, vehicle_drive, animal_move, use_item) is a new module and a line here."""
from . import player_move

REGISTRY = {module.KIND: module for module in (player_move,)}
