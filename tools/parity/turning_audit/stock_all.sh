#!/bin/zsh
# The stock side of the turning audit after sessions A (random presses, holds, quarter turns, diagonals: stock_sessions.sh) and B (A and D, W and S, steady holds): the loaded
# runs and the obstacle runs (C), the fall and get-up sets (four client starts), then the diagonal spam again (D: its first run had a leg wound from an earlier scenario; replay.lua
# now restores health before every scenario). Each start waits for the client lock (up to two hours) and runs behind the resource guard on the oracle copy.
#   nohup zsh tools/parity/turning_audit/stock_all.sh .local/turnaudit > .local/turnaudit/stock_all.log 2>&1 &
BASE=${1:-.local/turnaudit}
C=$BASE/corpus
session() {   # name seconds class...
  name=$1; secs=$2; shift 2
  args=()
  for cls in "$@"; do for f in $C/$cls/*.jsonl; do args+=(--script "$f"); done; done
  echo "== session $name: $((${#args[@]}/2)) scripts $(date -Is)"
  python3 tools/oracle/player_motion_stock.py "${args[@]}" --out $BASE/stock/$name --label ta$name --seconds $secs --lock-wait 7200
  echo "== session $name done $(date -Is) status $?"
}
# session C (loaded copies, fence, ob) was run first with this script; the falls follow, the owner's case (the loaded stumble) first
for set in stumble hard loaded light; do
  mkdir -p $BASE/lua
  sed "s/rawget(_G, \"FALLKC_SET\") or \"all\"/\"$set\"/" tests/oracle/traversal/fall_keychange.lua > $BASE/lua/fall_keychange_$set.lua
  echo "== falls $set $(date -Is)"
  python3 tools/oracle/resource_guard.py run --role motion --label fk$set -- python3 tools/oracle/client_motion.py --accept-tos --label fk$set --script $BASE/lua/fall_keychange_$set.lua --seconds 6000 --lock-wait 7200
  echo "== falls $set done $(date -Is) status $?"
done
session D 3000 dg
