#!/bin/zsh
# usage: queue.sh LISTFILE   runs, one after the other, the jobs of LISTFILE (one per line: "probe NAME PORT file1.lua [file2.lua ...]" or "cases NAME PORT file.jsonl ...").
# Each job takes its own slot behind the guard; at most one job of this queue runs at a time.
cd "$(dirname "$0")/../../.."
while read -r kind name port rest; do
  [[ -z $kind || $kind == \#* ]] && continue
  print "$(date +%T) start $kind $name"
  if [[ $kind == probe ]]; then ./tests/oracle/items_wave/run.sh $name $port ${=rest} > /dev/null 2>&1
  else ./tests/oracle/items_wave/run_cases.sh $name $port ${=rest} > /dev/null 2>&1; fi
  print "$(date +%T) done $name: $(tail -1 .local/scratch/$name.out)"
done < "$1"
