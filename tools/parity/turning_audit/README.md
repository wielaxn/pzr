# turning_audit harness

The turning, hard-turn, A and D spam, load, fall and get-up audit of 2026-11-16 (report: `docs/parity/turning-audit.md`). Statistical tier, stock against ours on the same key scripts.

```
python3 tools/parity/turning_audit/gen.py --out .local/turnaudit/corpus            # 578 scripts (seed 20261115); also the group `turnaudit` of tools/parity/player_motion/scripts.py (`ta_` names)
nohup zsh tools/parity/turning_audit/stock_sessions.sh .local/turnaudit &          # stock sessions A, B, C (random presses, spam, loaded copies, obstacles); each waits for the client lock
nohup zsh tools/parity/turning_audit/stock_all.sh .local/turnaudit &               # the stock's fall sets (fall_keychange.lua) and the diagonal spam again
python3 tools/parity/turning_audit/convert_run.py --run .local/motion/<run> --corpus .local/turnaudit/corpus --out .local/turnaudit/stock/B   # when the capture tool died after the client finished
python3 tools/parity/turning_audit/run_ours.py --corpus .local/turnaudit/corpus --out .local/turnaudit/ours_c --client BIN   # ours in the client (snapshot the binary first)
TURNAUDIT_SCRIPTS=.local/turnaudit/corpus TURNAUDIT_OUT=.local/turnaudit/probe cargo test --release -p pz-animation --test turning_audit_probe turning_audit_scripts   # ours in process, loaded scripts too (head `load`)
TURNAUDIT_FALLS=hard|light|loaded|stumble TURNAUDIT_OUT=.local/turnaudit/falls_ours cargo test --release -p pz-animation --test turning_audit_probe turning_audit_falls
python3 tools/parity/turning_audit/analyse.py --stock .local/turnaudit/stock/{A,B,C,D} --ours .local/turnaudit/ours_c [--prefix ad_ --detail NAME --range 0:80]
python3 tools/parity/turning_audit/load_report.py --logs .local/turnaudit/stock/B .local/turnaudit/stock/C --label stock      # loaded against unloaded
python3 tools/parity/turning_audit/fall_report.py --stock .local/motion/fk<set>-*/mod_output.jsonl --ours .local/turnaudit/falls_ours [--md] [--detail TAG]
```

Every cargo run in `systemd-run --user --scope -q -p MemoryMax=6G -p MemorySwapMax=0` with `-j 3`; every stock run behind the resource guard (the shell scripts do), silent, scratch profile, the client lock; never Steam.
Checked on the way: `analyse.py` leaves out a stock run with a leg wound (`WalkInjury` above 0) and one that starts down (`onback`, `wall`); the replay mod now restores health before every scenario.
The probe is validated against the client on the 404 unloaded scripts of the first corpus (section 0 of the report). Head field `load` N: axes then pencils to 1.02, 1.27, 1.52, 1.77 times the carrying limit (heavy-load level 1 to 4); the stock's `replay.lua` and
`fall_keychange.lua` and the probe do the same; our client's script runner does not know the field yet (task LOCO-LOAD-HEADER), so `run_ours.py` skips loaded scripts.

The fence stumble and its get-up (2026-11-16, report section 8): stock `python3 tools/oracle/resource_guard.py run --role motion -- python3 tools/oracle/client_motion.py --accept-tos --label stumblekeys --script tests/oracle/traversal/stumble_keys.lua` (sets in the script's head: `all` = variants, a, b, walk), the wall-hit objects `tests/oracle/traversal/wall_hit_objects.lua`; ours `STUMBLE_OUT=DIR cargo test --release -p pz-animation --test stumble_get_up_keys stumble_probe` (`STUMBLE_ONLY=run_W` filters); table `python3 tools/parity/turning_audit/stumble_report.py --stock .local/golden/traversal/stumblekeys-a/mod_output.jsonl --ours DIR [--only TEXT] [--detail TAG]`.
