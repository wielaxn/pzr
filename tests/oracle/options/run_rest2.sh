#!/bin/zsh
# More option experiments (after run_rest.sh).
cd "$(dirname "$0")/../../.."
P=tests/oracle/options
run() {
  local name=$1; shift
  local out
  out=$(timeout 330 python3 $P/run_with_files.py "$@" 2>&1)
  echo "$name $(echo "$out" | head -1)"
}
run e47_spawn --file "Server/pzr_oracle_spawnregions.lua=$P/inputs/e47_spawnregions.lua" --file "Server/pzr_oracle_spawnpoints.lua=$P/inputs/e47_spawnpoints.lua" -- --scenario explore --probe-lua $P/spawn_probe.lua --port 16491 --timeout 200 --keep-scratch
run e47_spawn_default -- --scenario explore --probe-lua $P/spawn_probe.lua --port 16491 --timeout 200 --keep-scratch
run e46c_strings --file "options.ini=$P/inputs/e46c_strings.ini.txt" -- --scenario explore --probe-lua $P/core_dump.lua --port 16491 --timeout 200 --keep-scratch
for t in max maxplus min minminus; do
  run e46_bounds_$t --file "options.ini=$P/inputs/e46_bounds_$t.ini.txt" -- --scenario explore --probe-lua $P/core_dump.lua --port 16491 --timeout 200 --keep-scratch
done
run e45b_flags_bad -- --scenario explore --probe-lua $P/server_dump.lua --port 16491 --timeout 200 --keep-scratch --server-arg=-port --server-arg=70000
export PZR_MODS=.local/scratch/option_mods
python3 $P/make_sandbox_mod.py ZzOptMod $P/inputs/e43_sandbox_options.txt > /dev/null
run e43_modoptions -- --scenario explore --probe-lua $P/mod_probe.lua --extra-mod .local/scratch/option_mods/ZzOptMod --port 16491 --timeout 200 --keep-scratch
python3 $P/make_sandbox_mod.py ZzOptModC --common $P/inputs/e43_sandbox_options.txt > /dev/null
run e43c_modcommon -- --scenario explore --probe-lua $P/mod_probe.lua --extra-mod .local/scratch/option_mods/ZzOptModC --port 16491 --timeout 200 --keep-scratch
for x in x1 x2 x3 x4 x5 x6_noversion x7_version2 x8_unknownblock x9_blockcase; do
  python3 $P/make_sandbox_mod.py ZzOptX $P/inputs/e43$x.txt > /dev/null
  run e43$x -- --scenario explore --probe-lua $P/mod_probe.lua --extra-mod .local/scratch/option_mods/ZzOptX --port 16491 --timeout 70 --keep-scratch
done
# E44b: a save folder written by an earlier run (SAVE_DIR env) with a different SandboxVars file; E44c: no SandboxVars file.
if [ -n "$SAVE_DIR" ]; then
  run e44b_bin_vs_file --file "Server/pzr_oracle_SandboxVars.lua=$P/inputs/e44b_sandbox.lua" --tree "Saves/Multiplayer/pzr_oracle=$SAVE_DIR" -- --scenario explore --probe-lua $P/sandbox_dump.lua --port 16491 --timeout 200 --keep-scratch
  run e44c_bin_nofile --tree "Saves/Multiplayer/pzr_oracle=$SAVE_DIR" -- --scenario explore --probe-lua $P/sandbox_dump.lua --port 16491 --timeout 200 --keep-scratch
fi
run core_options_dump -- --scenario explore --probe-lua $P/core_options_dump.lua --port 16491 --timeout 200 --keep-scratch
printf '%s\n' 'Version=1' '# comment' 'Zombies=2' 'WaterShutModifier=5' 'ElecShutModifier=6' 'Speed=1' 'Sight=2' 'DayLength=8' 'CarSpawnRate=3' 'FoodLoot=3' 'SprinterPercentage=77' 'Rain=abc' 'Temperature' > $P/inputs/e42_hand1.cfg.txt
run e42b_presets_v1 --file "Sandbox Presets/ZzHand1.cfg=$P/inputs/e42_hand1.cfg.txt" -- --scenario explore --probe-lua $P/presets.lua --port 16491 --timeout 200 --keep-scratch
