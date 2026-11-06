#!/usr/bin/env python3
"""Checks spec/sim/calendar-climate.md (temperature part) against the oracle: model_temperature.py against the golden runs of tests/sim/cases/temperature.
Golden: python3 tools/oracle/sim.py --cases tests/sim/cases/temperature/<name>.jsonl --id temperature_<name> --bot"""
import sys
sys.path.insert(0, __import__("os").path.dirname(__file__))
import simcheck
import model_temperature

if __name__ == "__main__":
    names = [a for a in sys.argv[1:] if not a.startswith("-") and not a.isdigit()] or ["static", "air", "nodes", "core", "trace", "mixed", "moodle"]
    sys.argv = [sys.argv[0]] + [a for a in sys.argv[1:] if a.startswith("-") or a.isdigit()]
    sys.exit(simcheck.main(model_temperature.run_model, "temperature", names))
