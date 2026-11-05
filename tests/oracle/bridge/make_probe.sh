#!/bin/zsh
# usage: make_probe.sh NAME  -> concatenates probes/prelude.lua and probes/NAME.lua into .local/bridge/NAME.full.lua, runs it, writes .local/bridge/NAME.txt
cd "$(dirname "$0")/../../.." || exit 1
n="$1"
cat tests/oracle/bridge/probes/prelude.lua "tests/oracle/bridge/probes/$n.lua" > ".local/bridge/$n.full.lua"
tests/oracle/bridge/run.sh ".local/bridge/$n.full.lua" ".local/bridge/$n.txt"
