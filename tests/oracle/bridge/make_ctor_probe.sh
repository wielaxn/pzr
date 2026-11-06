#!/bin/zsh
# usage: make_ctor_probe.sh FIRST COUNT  -> builds probe b20 for candidate lines FIRST..FIRST+COUNT-1 of .local/bridge/ctor_candidates.txt, runs it in debug mode,
# writes .local/bridge/b20_FIRST.txt (candidates come from the api_dump golden: classes with a class table and `new` and no instance from the first crawl).
cd "$(dirname "$0")/../../.." || exit 1
first="$1"; count="$2"
list=$(sed -n "${first},$((first+count-1))p" .local/bridge/ctor_candidates.txt | awk '{printf "\"%s\", ", $0}')
sed "s|--CANDIDATES--|${list}|" tests/oracle/bridge/probes/b20_ctor_args.lua > .local/bridge/b20_${first}.lua
cat tests/oracle/bridge/probes/prelude.lua .local/bridge/b20_${first}.lua > .local/bridge/b20_${first}.full.lua
DEBUG=1 tests/oracle/bridge/run.sh ".local/bridge/b20_${first}.full.lua" ".local/bridge/b20_${first}.txt"
