#!/bin/zsh
# Runs one bridge probe on the stock dedicated server (explore scenario, not debug mode unless DEBUG=1) and prints the result lines.
# usage: tests/oracle/bridge/run.sh PROBE.lua OUT.txt
cd "$(dirname "$0")/../../.." || exit 1
extra=(--ndebug)
[[ -n "$DEBUG" ]] && extra=()
timeout 500 python3 tests/oracle/erosion/run_probe.py "$1" --out "$2" "${extra[@]}" --timeout 300 --port "${PORT:-17261}"
