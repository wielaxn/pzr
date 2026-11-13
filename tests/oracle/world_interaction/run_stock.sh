#!/usr/bin/env bash
# Stock-client runs for spec/sim/world-interaction.md and world-containers.md (one at a time, behind the resource guard and the client lock, silenced, private display, scratch profile).
#   tests/oracle/world_interaction/run_stock.sh PART        PART = menus | menus_rest | interact
# Results: .local/motion/wi-PART-<run id>/ (mod_output.jsonl). Reports:
#   python3 tests/oracle/world_interaction/menus_report.py show RUN_DIR      (menus, menus_rest)
#   python3 tests/oracle/world_interaction/interact_report.py RUN_DIR        (interact)
# Never launch the game any other way (no Steam, no start script of the install): docs/parity/oracle.md.
set -euo pipefail
cd "$(dirname "$0")/../../.."
part="${1:?part: menus | menus_rest | interact}"
script="tests/oracle/world_interaction/${part}_client.lua"
exec python3 tools/oracle/resource_guard.py run --role motion --label "wi-$part" -- \
  python3 tools/oracle/client_motion.py --accept-tos --label "wi-$part" --seconds 1500 --script "$script"
