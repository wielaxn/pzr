#!/bin/zsh
# Creation sweep: one server run per trait set of create_sets.json (label -> trait types) that has no golden yet; the bot creates its
# character with the traits and probe s2 reads what the server holds. Golden: .local/golden/sim/skills_cr_<label>.
# usage: tests/oracle/skills/run_create_sweep2.sh [label ...]
cd "$(dirname "$0")/../../.."
for n in traitcap climbpen levels; do
  [[ $n != levels ]] && ls .local/golden/sim/skills_$n/2026* > /dev/null 2>&1 && continue
  python3 tools/oracle/resource_guard.py run --role skills -- python3 tools/oracle/sim.py --cases tests/sim/cases/skills/$n.jsonl --id skills_$n --bot --fast-stop --port 27630 > /tmp/claude-1000/g_$n.log 2>&1
done
labels=("$@")
[[ $#labels -eq 0 ]] && labels=($(python3 -c "import json;print(' '.join(json.load(open('tests/oracle/skills/create_sets.json'))))"))
for label in $labels; do
  ls .local/golden/sim/skills_cr_$label/2026* > /dev/null 2>&1 && continue
  args=("${(@f)$(python3 -c "import json,sys;[print('--bot-trait\n'+t) for t in json.load(open('tests/oracle/skills/create_sets.json'))['$label']]")}")
  [[ -z "$args[1]" ]] && args=()
  python3 tools/oracle/resource_guard.py run --role skills -- python3 tools/oracle/sim.py --script tests/oracle/skills/s2_bot_player.lua --id skills_cr_$label --bot --fast-stop --port 27630 "${args[@]}" > /tmp/claude-1000/cr_$label.log 2>&1
done
