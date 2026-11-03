#!/bin/zsh
# Sandbox file experiments: one run per input file; prints "<input> <run id>".
cd "$(dirname "$0")/../../.."
for f in a_sandbox b_sandbox_v2 c_sandbox_v3 d_sandbox_noversion e_sandbox_badversion f_sandbox_empty g_sandbox_syntax h_sandbox_nothing i_sandbox_v5 j_sandbox_nonstring_key; do
  out=$(timeout 300 python3 tests/oracle/options/run_with_files.py --file "Server/pzr_oracle_SandboxVars.lua=tests/oracle/options/inputs/e40$f.lua" -- --scenario explore --probe-lua tests/oracle/options/sandbox_dump.lua --port 16491 --timeout 200 --keep-scratch 2>&1)
  echo "e40$f $(echo "$out" | head -1)"
done
