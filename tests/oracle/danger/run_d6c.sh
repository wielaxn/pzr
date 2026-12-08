#!/bin/zsh
cd "$(dirname "$0")/../../.."
python3 tests/oracle/danger/danger_run.py d6c_health "Pz.d6 = { mode = 'health' }" --main d6_ui.lua --seconds 420 | cut -c1-260
