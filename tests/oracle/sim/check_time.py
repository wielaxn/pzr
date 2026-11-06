#!/usr/bin/env python3
"""Checks spec/sim/calendar-climate.md (calendar part) against the oracle: model_calendar.py against the golden runs of tests/sim/cases/time.
Golden: python3 tools/oracle/sim.py --cases tests/sim/cases/time/<name>.jsonl --id time_<name> --bot"""
import sys
sys.path.insert(0, __import__("os").path.dirname(__file__))
import simcheck
import model_calendar

if __name__ == "__main__":
    sys.exit(simcheck.main(model_calendar.run_model, "time", ["midnight", "nights", "age", "start", "calendar", "step", "long"]))
