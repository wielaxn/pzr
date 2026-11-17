#!/bin/zsh
# After stock_all.sh: the loaded fall set again without the trial that left the character lying (see fall_keychange.lua), then that trial alone.
BASE=${1:-.local/turnaudit}
until grep -q "session D done" $BASE/stock_all2.log; do sleep 30; done
for set in loaded loadedstuck; do
  sed "s/rawget(_G, \"FALLKC_SET\") or \"all\"/\"$set\"/" tests/oracle/traversal/fall_keychange.lua > $BASE/lua/fall_keychange_$set.lua
  echo "== falls $set $(date -Is)"
  python3 tools/oracle/resource_guard.py run --role motion --label fk${set}2 -- python3 tools/oracle/client_motion.py --accept-tos --label fk${set}2 --script $BASE/lua/fall_keychange_$set.lua --seconds 6000 --lock-wait 7200
  echo "== falls $set done $(date -Is) status $?"
done
