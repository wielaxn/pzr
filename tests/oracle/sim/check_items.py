#!/usr/bin/env python3
"""Checks spec/sim/items-containers.md against the oracle: model (model_items.py) against golden runs of the cases in
tests/sim/cases/items/. Golden runs: python3 tools/oracle/sim.py --cases tests/sim/cases/items/<name>.jsonl --id items_<name> --bot"""
import sys
sys.path.insert(0, __import__("os").path.dirname(__file__))
import simcheck
from model_items import run_model

if __name__ == "__main__":
    sys.exit(simcheck.main(run_model, "items", ["capacity", "weights", "room", "transfer", "food_state", "food_weight", "food_aging", "food_fridge", "fluids", "drainable", "condition"]))
