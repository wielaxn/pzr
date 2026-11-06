#!/bin/zsh
# usage: isolate.sh NAME TAG N1 N2 ...  runs each numbered T call of probe NAME in its own server run (60 s limit) and
# collects the lines in .local/lua_vm/NAME.TAG.txt. For calls that can hang or take the host script down.
cd "$(dirname "$0")/../../.." || exit 1
name=$1; tag=$2; shift 2
: > ".local/lua_vm/$name.$tag.txt"
for n in "$@"; do
  python3 tests/oracle/lua_vm/run.py $name --only $n --timeout 60 --tag "only$n" > ".local/lua_vm/$name.only$n.log" 2>&1
  { echo "== $n"; cat ".local/lua_vm/$name.only$n.txt"; grep -o "probe_error=.*" ".local/lua_vm/$name.only$n.log" | head -1; } >> ".local/lua_vm/$name.$tag.txt"
done
echo done
