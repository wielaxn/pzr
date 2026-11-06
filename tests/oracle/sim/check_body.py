#!/usr/bin/env python3
"""Checks spec/sim/body-skills.md against the oracle: model_body.py (and model_skills.py) against the golden runs of
tests/sim/cases/body and tests/sim/cases/skills. Golden: python3 tools/oracle/sim.py --cases tests/sim/cases/body/<name>.jsonl --id body_<name> --bot"""
import sys
sys.path.insert(0, __import__("os").path.dirname(__file__))
import simcheck
import model_body, model_skills

if __name__ == "__main__":
    rc = simcheck.main(model_body.run_model, "body", ["rates", "moodles"])
    rc |= simcheck.main(model_skills.run_model, "skills", ["xp"])
    rc |= simcheck.main(model_skills.run_strength_model, "skills", ["strength"])
    sys.exit(rc)
