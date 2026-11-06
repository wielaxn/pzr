#!/bin/zsh
# usage: run.sh RUNNAME PORT PROBE.lua [PROBE2.lua ...]   runs probes in one stock server session: the shared helpers of the fire / power / fluids
# probes first, then probes/lib.lua, then the given files (delegates to that launcher: guard, one slot, silent, fast stop; paths from the repository root)
cd "$(dirname "$0")/../../.."
id=$1; port=$2; shift 2
exec tests/oracle/fire_power_fluids/run.sh $id $port tests/oracle/fire_power_fluids/probes/lib.lua tests/oracle/clothing/probes/lib.lua "$@"
