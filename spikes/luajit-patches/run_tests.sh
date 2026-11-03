#!/usr/bin/env bash
# Correctness suite for one build (see build.sh): probe battery (JIT on, JIT on with every loop compiled at once,
# JIT off), the table-order model check, constructor order and JIT sanity in the same three modes, the shipped-Lua
# load check. Usage: spikes/luajit-patches/run_tests.sh <variant> [rounds]   (variant = a build.sh variant name)
# Probe outputs: .local/spikes/luajit-patches/vmprobe_<variant>{,_hot,_off}{,_stdlib,_surface}.jsonl
set -uo pipefail
variant=$1; rounds=${2:-20000}
here=$(cd "$(dirname "$0")" && pwd); root=$(cd "$here/../.." && pwd)
out="$root/.local/spikes/luajit-patches"; bin="${LJP_BIN:-$out/target-$variant/release/ljp}"   # LJP_BIN: the sanitizer build lives under x86_64-unknown-linux-gnu/
export LJP_JITLIB=$(dirname "$(find "$out/target-$variant" -name vmdef.lua | head -1)")/..
cd "$root"
modes=("on:" "hot:--hotloop 1" "off:--jit off")
cases="$out/numtext_cases.lua"   # number text against Python's shortest round-trip digits (patch 0003)
[ -e "$cases" ] || python3 -I "$here/analysis/gen_numtext_cases.py" "$cases" 200000
for m in "${modes[@]}"; do
  tag=${m%%:*}; flags=(${m#*:})
  suffix=$([ "$tag" = on ] && echo "" || echo "_$tag")
  "$bin" probe "$variant$suffix" "${flags[@]}" > /dev/null
  echo "[$tag] $(ORDER_ROUNDS=$rounds "$bin" eval "$here/tests/order_model_check.lua.in" "${flags[@]}" 2>&1 | grep -a 'ORDER-CHECK\|eval failed' | head -1)"
  echo "[$tag] $("$bin" eval "$here/tests/constructor_order.lua.in" "${flags[@]}" 2>&1 | grep -a 'CONSTRUCTOR-ORDER\|FAIL\|eval failed' | head -3 | tr '\n' ' ')"
  "$bin" eval "$here/tests/jit_sanity.lua.in" "${flags[@]}" > "$out/jit_sanity_${variant}_$tag.txt" 2>&1
  echo "[$tag] $("$bin" eval "$cases" "${flags[@]}" 2>&1 | tail -1)"
  for t in "$here"/tests/patch_*.lua.in; do
    [ -e "$t" ] && echo "[$tag] $(basename "$t"): $("$bin" eval "$t" "${flags[@]}" 2>&1 | tail -1)"
  done
done
# Results computed by the JIT must equal the interpreter's.
# (result lines are tab separated; sanitizer reports, which share the file in sanitizer runs, are not)
jres() { grep -a $'\t' "$out/jit_sanity_${variant}_$1.txt" | grep -av ^sinking | cut -f1-3; }
if diff <(jres on) <(jres off) > /dev/null && diff <(jres hot) <(jres off) > /dev/null; then
  echo "jit sanity: results identical with JIT on, hot and off"
else
  echo "jit sanity: RESULTS DIFFER"; diff <(jres on) <(jres off); diff <(jres hot) <(jres off)
fi
"$bin" load "ljp_$variant" | grep -E '^files=' | sed 's/^/load: /'
python3 -I "$here/analysis/probe_matrix.py" "$root" "$variant" "${variant}_hot" "${variant}_off" "${variant}_surface" "${variant}_hot_surface" "${variant}_off_surface" | tail -2
