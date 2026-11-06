#!/bin/zsh
# Creation sweep: one server run per trait set, the bot creates its character with the traits, probe s2 reads the result.
# usage: tests/oracle/skills/run_create_sweep.sh   (golden: .local/golden/sim/skills_cr_<label>)
cd "$(dirname "$0")/../../.."
typeset -A SETS
SETS=(
 none ""
 athletic "base:athletic"
 strong "base:strong"
 stout "base:stout"
 fit "base:fit"
 feeble "base:fit"
 weak "base:weak"
 unfit "base:unfit"
 outofshape "base:out of shape"
 obese "base:obese"
 overweight "base:overweight"
 underweight "base:underweight"
 veryunderweight "base:very underweight"
 big3 "base:athletic base:strong base:fit"
 low3 "base:unfit base:weak base:obese"
 mixed "base:strong base:feeble"
 others "base:handy base:hunter base:jogger base:gymnast"
)
SETS[feeble]="base:feeble"
for label in ${(k)SETS}; do
  args=()
  for t in ${=SETS[$label]}; do args+=(--bot-trait "$t"); done
  [[ $label == "outofshape" ]] && args=(--bot-trait "base:out of shape")
  [[ $label == "veryunderweight" ]] && args=(--bot-trait "base:very underweight")
  python3 tools/oracle/resource_guard.py run --role skills -- python3 tools/oracle/sim.py --script tests/oracle/skills/s2_bot_player.lua --id skills_cr_$label --bot --fast-stop --port 27630 "${args[@]}" > /tmp/claude-1000/cr_$label.log 2>&1
done
