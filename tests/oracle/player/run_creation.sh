#!/bin/zsh
# F1: the creation and start probes (server only). One run joins creation_probe.lua, creation_lua_probe.lua and creation_items_probe.lua.
# Golden: .local/golden/sim/player_creation/<run>/out.jsonl ; check with: python3 tests/oracle/player/check_creation.py
cd "$(dirname "$0")/../../.."
flock /home/user/Desktop/horse/pzr/.local/player-oracle.lock python3 tools/oracle/resource_guard.py run --role player -- \
	python3 tools/oracle/sim.py --script tests/oracle/player/creation_all.lua --id player_creation --bot --fast-stop --port 27651 --timeout 600 --timeout-ticks 20000
# the multiplayer wire path with a boost map: tests/oracle/player/run_wire.sh
# the single-player start in the stock client (needs the client lock): see creation_client.lua
