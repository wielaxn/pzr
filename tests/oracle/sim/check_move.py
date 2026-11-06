#!/usr/bin/env python3
"""Checks spec/sim/movement-combat.md rules V1 to V9 against the oracle: model_move.py against the golden runs of tests/sim/cases/move.
Golden: tests/oracle/sim/run_move.sh"""
import sys
sys.path.insert(0, __import__("os").path.dirname(__file__))
import simcheck
import model_move

if __name__ == "__main__":
    names = ["endurance", "load", "sprint", "shoes", "bags", "torso", "legs", "pain", "adrenaline", "combined"]
    sys.exit(simcheck.main(model_move.run_model, "move", names, prefix="move"))
