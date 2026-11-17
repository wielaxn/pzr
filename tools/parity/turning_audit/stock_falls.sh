#!/bin/zsh
# The stock side of the fall part of the turning audit: tests/oracle/traversal/fall_keychange.lua in four sets (a client start each), after the corpus sessions are done.
#   nohup zsh tools/parity/turning_audit/stock_falls.sh .local/turnaudit > .local/turnaudit/stock_falls.log 2>&1 &
BASE=${1:-.local/turnaudit}
until grep -q "session C done" $BASE/stock.log; do sleep 20; done
for set in hard stumble loaded light; do
  sed "s/rawget(_G, \"FALLKC_SET\") or \"all\"/\"$set\"/" tests/oracle/traversal/fall_keychange.lua > $BASE/lua/fall_keychange_$set.lua
  echo "== falls $set $(date -Is)"
  python3 tools/oracle/resource_guard.py run --role motion --label fk$set -- python3 tools/oracle/client_motion.py --accept-tos --label fk$set --script $BASE/lua/fall_keychange_$set.lua --seconds 6000 --lock-wait 3600
  echo "== falls $set done $(date -Is) status $?"
done
