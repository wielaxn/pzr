#!/bin/zsh
# Usage: run-quiet.sh <bench-groups> <outfile>
# Runs `entity-store-spike bench <groups>` only while no dedicated game server process exists, with a
# 1-second sampler of the server count. A run that saw a server is discarded and repeated.
cd "${0:A:h}" || exit 1
G=$1; OUT=$2
servers() { pgrep -f 'zombie/network/Game[S]erver' | wc -l }
for attempt in $(seq 1 40); do
  while [ "$(servers)" != 0 ]; do sleep 3; done
  S=$(mktemp)
  ( while true; do echo "$(date +%T) servers=$(servers) load=$(cut -d' ' -f1 /proc/loadavg)"; sleep 1; done ) > "$S" & SP=$!
  T0=$(date -Is)
  ./target/release/entity-store-spike bench "$G" > "$OUT.tmp" 2>&1
  T1=$(date -Is)
  kill $SP
  if grep -q 'servers=[1-9]' "$S"; then echo "attempt $attempt group $G overlapped a server, discarded"; continue; fi
  mv "$OUT.tmp" "$OUT"
  { echo "group $G start $T0 end $T1 attempt $attempt"
    echo "server seen during run: no ($(wc -l < "$S") one-second samples, all servers=0)"
    echo "load average at samples: min $(sed 's/.*load=//' "$S" | sort -n | head -1) max $(sed 's/.*load=//' "$S" | sort -n | tail -1)"; } > "$OUT.quiet"
  cat "$OUT.quiet"; exit 0
done
echo "gave up"; exit 1
