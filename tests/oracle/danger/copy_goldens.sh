#!/bin/zsh
# copies the client runs of the danger probes (.local/motion/danger_*) to .local/golden/danger_probes/<label> (not committed): rows, result and shots
cd "$(dirname "$0")/../../.."
for d in .local/motion/danger_*(N); do
  [[ -f $d/mod_output.jsonl ]] || continue
  label=${${d:t}#danger_}; label=${label%-*-*}
  case $label in d1_pilot|d1_full|d2_full) continue;; esac
  dest=.local/golden/danger_probes/$label
  mkdir -p $dest
  cp $d/mod_output.jsonl $d/result.json $dest/ 2>/dev/null
  [[ -d $d/shots ]] && { mkdir -p $dest/shots; cp $d/shots/*.png $dest/shots/ 2>/dev/null; }
done
ls .local/golden/danger_probes | wc -l
