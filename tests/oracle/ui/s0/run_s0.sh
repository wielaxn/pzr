#!/usr/bin/env bash
# S0 stock runs (one at a time, behind the resource guard and the client lock): the new solo game's start as the stock client does it.
#   tests/oracle/ui/s0/run_s0.sh CASE      CASE = base | police | doctor_nozombies   (the folder of the choice file; base has none)
# Result: .local/ui/s0-CASE-<run id>/ (mod_output.jsonl with the rows s0_choice, s0_event, s0_snap, s0_clock; cache_files.txt). Check: python3 tests/oracle/ui/check_s0_start.py
set -euo pipefail
cd "$(dirname "$0")/../../../.."
case_name="${1:?case}"
extra=()
if [ -f "tests/oracle/ui/s0/$case_name/s0_choice.txt" ]; then extra=(--extra-lua "tests/oracle/ui/s0/$case_name/s0_choice.txt"); fi
exec python3 tools/oracle/resource_guard.py run --role ui -- python3 tools/oracle/ui_oracle.py --accept-tos --label "s0-$case_name" \
  --script tests/oracle/ui/probes/S0_start_hooks.lua --script tests/oracle/ui/probes/S0_world_after.lua "${extra[@]}"
