#!/bin/zsh
# Last batch: old zombies.ini import, VERSION 1 day length, save folder versus server file.
cd "$(dirname "$0")/../../.."
P=tests/oracle/options
export SAVE_DIR=$(ls -d .local/scratch/*-b1d24e/Saves/Multiplayer/pzr_oracle)
run() {
  local name=$1; shift
  local out
  out=$(timeout 330 python3 $P/run_with_files.py "$@" 2>&1)
  echo "$name $(echo "$out" | head -1)"
}
run e40k --file "Server/pzr_oracle_SandboxVars.lua=$P/inputs/e40k_sandbox_v1_daylength9.lua" -- --scenario explore --probe-lua $P/sandbox_dump.lua --port 16491 --timeout 200 --keep-scratch
run e48a_zombies_ini --file "Server/pzr_oracle_zombies.ini=$P/inputs/e48_zombies.ini.txt" -- --scenario explore --probe-lua $P/sandbox_dump.lua --port 16491 --timeout 200 --keep-scratch
run e48b_zombies_ini_and_lua --file "Server/pzr_oracle_zombies.ini=$P/inputs/e48_zombies.ini.txt" --file "Server/pzr_oracle_SandboxVars.lua=$P/inputs/e48b_sandbox.lua" -- --scenario explore --probe-lua $P/sandbox_dump.lua --port 16491 --timeout 200 --keep-scratch
run e44b_bin_vs_file --file "Server/pzr_oracle_SandboxVars.lua=$P/inputs/e44b_sandbox.lua" --tree "Saves/Multiplayer/pzr_oracle=$SAVE_DIR" -- --scenario explore --probe-lua $P/sandbox_dump.lua --port 16491 --timeout 200 --keep-scratch
run e44c_bin_nofile --tree "Saves/Multiplayer/pzr_oracle=$SAVE_DIR" -- --scenario explore --probe-lua $P/sandbox_dump.lua --port 16491 --timeout 200 --keep-scratch
run e49_set_api -- --scenario explore --probe-lua $P/set_probe.lua --port 16491 --timeout 200 --keep-scratch
