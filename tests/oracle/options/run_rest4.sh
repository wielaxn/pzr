#!/bin/zsh
# frame rate range (needs uncappedFPS=false to be kept)
cd "$(dirname "$0")/../../.."
P=tests/oracle/options
for v in 244 245 24 23; do
  out=$(timeout 330 python3 $P/run_with_files.py --file "options.ini=$P/inputs/e46_frame_$v.ini.txt" -- --scenario explore --probe-lua $P/core_dump.lua --port 16491 --timeout 200 --keep-scratch 2>&1)
  echo "e46_frame_$v $(echo "$out" | head -1)"
done
