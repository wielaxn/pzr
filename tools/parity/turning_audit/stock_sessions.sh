#!/bin/zsh
# The stock side of the turning audit: the corpus in four sessions (one client start each), then the fall sessions. Run once, in the background:
#   nohup zsh tools/parity/turning_audit/stock_sessions.sh .local/turnaudit > .local/turnaudit/stock.log 2>&1 &
# Each session waits for the client lock (up to an hour), runs behind the resource guard on the oracle copy, silent, scratch profile.
BASE=${1:-.local/turnaudit}
C=$BASE/corpus
session() {   # name seconds class...
  name=$1; secs=$2; shift 2
  args=()
  for cls in "$@"; do for f in $C/$cls/*.jsonl; do args+=(--script "$f"); done; done
  echo "== session $name: $((${#args[@]}/2)) scripts $(date -Is)"
  python3 tools/oracle/player_motion_stock.py "${args[@]}" --out $BASE/stock/$name --label ta$name --seconds $secs --lock-wait 3600
  echo "== session $name done $(date -Is) status $?"
}
session A 5400 rnd hold qt dg
session B 6000 ad ws
session C 6000 ld1 ld2 ld3 ld4 fence
