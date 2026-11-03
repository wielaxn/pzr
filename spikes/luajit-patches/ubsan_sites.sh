#!/usr/bin/env bash
# Unique UBSan sites (file:line:col and message with numbers removed) of a sanitizer run; saved as sites.txt.
# `ubsan_sites.sh <variant>` prints the count; `ubsan_sites.sh <variant> <baseline-variant>` lists sites not in the baseline.
here=$(cd "$(dirname "$0")" && pwd); root=$(cd "$here/../.." && pwd); san="$root/.local/spikes/luajit-patches/san"
cat "$san/$1"/stderr.* 2>/dev/null | grep -a 'runtime error' | sed -E 's/[0-9]+ by [0-9]+/N by N/; s/0x[0-9a-f]+/ADDR/g; s/of -?[0-9.e+-]+ (by|to)/of N \1/; s/value -?[0-9.e+-]+ is outside/value N is outside/' | sort -u > "$san/$1/sites.txt"
echo "ubsan sites ($1): $(wc -l < "$san/$1/sites.txt")"
if [ -n "${2:-}" ]; then
  [ -e "$san/$2/sites.txt" ] || "$0" "$2" > /dev/null
  echo "-- sites in $1 but not in $2 (by file:line) --"
  comm -23 <(cut -d: -f1,2 "$san/$1/sites.txt" | sort -u) <(cut -d: -f1,2 "$san/$2/sites.txt" | sort -u)
fi
