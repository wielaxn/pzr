#!/bin/zsh
# Server option file experiments (invented ini lines appended to the runner's generated ini).
cd "$(dirname "$0")/../../.."
for f in a_server b_crlf c_emptykey; do
  ext=ini
  out=$(timeout 300 python3 tests/oracle/options/run_with_files.py --ini-extra tests/oracle/options/inputs/e41$f.$ext.txt -- --scenario explore --probe-lua tests/oracle/options/server_dump.lua --port 16491 --timeout 200 --keep-scratch 2>&1)
  echo "e41$f $(echo "$out" | head -1)"
done
