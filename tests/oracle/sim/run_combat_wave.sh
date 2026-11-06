#!/usr/bin/env bash
# Runs the combat-wave cases of spec/sim/combat-hit.md on the stock server, each wave in ONE run (one server slot; the server's heap dies after about 3,000
# made characters or zombies, so a wave stays below that).
# usage: tests/oracle/sim/run_combat_wave.sh [wave] [port]      wave 1 (default): hit weaponlevel hitpart critranged jam2 -> golden combatw
#                                                               wave 2: combatspeed combatspeedall                       -> golden combatw2
#                                                               wave 3: combatspeed2 weather                             -> golden combatw3
set -u
cd "$(dirname "$0")/../../.."
WAVE=${1:-1}
if [ "$WAVE" = 6 ]; then FILES="hit3"; ID=combatw6; PORT=${2:-27657}
elif [ "$WAVE" = 5 ]; then FILES="phobia nutrition"; ID=combatw5; PORT=${2:-27656}
elif [ "$WAVE" = 4 ]; then FILES="hit2"; ID=combatw4; PORT=${2:-27655}
elif [ "$WAVE" = 3 ]; then FILES="combatspeed2 weather"; ID=combatw3; PORT=${2:-27654}
elif [ "$WAVE" = 2 ]; then FILES="combatspeed combatspeedall"; ID=combatw2; PORT=${2:-27653}; else FILES="hit weaponlevel hitpart critranged jam2"; ID=combatw; PORT=${2:-27650}; fi
python3 tools/regen_tables.py --missing >/dev/null
mkdir -p .local/combat
: > ".local/combat/wave_$ID.jsonl"
for f in $FILES; do cat "tests/sim/cases/combat/$f.jsonl" >> ".local/combat/wave_$ID.jsonl"; done
python3 tools/oracle/sim.py --bot --port "$PORT" --timeout 580 --cases ".local/combat/wave_$ID.jsonl" --id "$ID" 2>&1 | grep -E "run |FAIL|rror"
