#!/bin/zsh
# Remaining option experiments, run one after the other (one server at a time, port 16491).
cd "$(dirname "$0")/../../.."
P=tests/oracle/options
run() {  # name, then arguments of run_with_files.py
  local name=$1; shift
  local out
  out=$(timeout 330 python3 $P/run_with_files.py "$@" 2>&1)
  echo "$name $(echo "$out" | head -1)"
}
run e41a_server --ini-extra $P/inputs/e41a_server.ini.txt -- --scenario explore --probe-lua $P/server_dump.lua --port 16491 --timeout 200 --keep-scratch
run e41c_emptykey --ini-extra $P/inputs/e41c_emptykey.ini.txt -- --scenario explore --probe-lua $P/server_dump.lua --port 16491 --timeout 60 --keep-scratch
run sandbox_default -- --scenario explore --probe-lua $P/sandbox_dump.lua --port 16491 --timeout 200 --keep-scratch
run e42_presets --file "Sandbox Presets/ZzHand.cfg=$P/inputs/e42_hand.cfg.txt" --file "Sandbox Presets/ZzHand6.cfg=$P/inputs/e42_hand6.cfg.txt" -- --scenario explore --probe-lua $P/presets.lua --port 16491 --timeout 200 --keep-scratch
export PZR_MODS=.local/scratch/option_mods
python3 $P/make_sandbox_mod.py ZzOptMod $P/inputs/e43_sandbox_options.txt > /dev/null
run e43_modoptions -- --scenario explore --probe-lua $P/mod_probe.lua --extra-mod .local/scratch/option_mods/ZzOptMod --port 16491 --timeout 200 --keep-scratch
python3 $P/make_sandbox_mod.py ZzOptModC --common $P/inputs/e43_sandbox_options.txt > /dev/null
run e43c_modcommon -- --scenario explore --probe-lua $P/mod_probe.lua --extra-mod .local/scratch/option_mods/ZzOptModC --port 16491 --timeout 200 --keep-scratch
run e44a_save --file "Server/pzr_oracle_SandboxVars.lua=$P/inputs/e44a_sandbox.lua" -- --scenario explore --probe-lua $P/save_probe.lua --port 16491 --timeout 200 --keep-scratch
run e45_flags -- --scenario explore --probe-lua $P/server_dump.lua --port 16491 --timeout 200 --keep-scratch --server-arg=-port --server-arg=16495 --server-arg=-udpport --server-arg=16496 --server-arg=-steamvac --server-arg=false --server-arg=-bogus --server-arg=-seed=ZzSeed
run e46_core --file "options.ini=$P/inputs/e46_options.ini.txt" -- --scenario explore --probe-lua $P/core_dump.lua --port 16491 --timeout 200 --keep-scratch
run e46b_core8 --file "options.ini=$P/inputs/e46b_options_v8.ini.txt" -- --scenario explore --probe-lua $P/core_dump.lua --port 16491 --timeout 200 --keep-scratch
run core_default -- --scenario explore --probe-lua $P/core_dump.lua --port 16491 --timeout 200 --keep-scratch
