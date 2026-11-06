#!/usr/bin/env bash
# Runs the tunable-constants cases of spec/sim/tunable-constants.md on the stock server, one server at a time.
# usage: tests/oracle/sim/run_tunables.sh [port]   (the golden runs go to .local/golden/sim/tun_*)
set -u
cd "$(dirname "$0")/../../.."
PORT=${1:-27655}
CASES=tests/sim/cases/tunables
MODS=tests/oracle/sim/tune_mods
run() {   # run <cases file> <golden id> [--mod-file ...]
  local file=$1 id=$2; shift 2
  timeout 280 python3 tools/oracle/sim.py --bot --port "$PORT" --timeout 240 --cases "$CASES/$file" --id "$id" "$@" 2>&1 | tail -4
}
run start.jsonl tun_start_control
run live.jsonl tun_live
run start.jsonl tun_start_early_shared --mod-file media/lua/shared/PzrTune.lua=$MODS/early_shared.lua
run start.jsonl tun_start_early_server --mod-file media/lua/server/PzrTune.lua=$MODS/early_server.lua
run start.jsonl tun_start_early_replace --mod-file media/lua/server/PzrTune.lua=$MODS/early_replace.lua
run start.jsonl tun_start_on_game_boot --mod-file media/lua/server/PzrTune.lua=$MODS/on_game_boot.lua
run start.jsonl tun_start_on_server_started --mod-file media/lua/server/PzrTune.lua=$MODS/on_server_started.lua
# expected to be discarded: the server cannot finish start-up without the key (spec T4)
run start.jsonl tun_start_early_nil --mod-file media/lua/server/PzrTune.lua=$MODS/early_nil.lua
run start.jsonl tun_start_early_server_again --mod-file media/lua/server/PzrTune.lua=$MODS/early_server.lua
