# DANGER probes on the stock (DANGER-PROBE-1 to 6, 2026-11-23)

Stock only: servers through `tools/oracle/sim.py` behind `tools/oracle/resource_guard.py` (`run_server.sh`), clients through `tools/oracle/client_motion.py` behind the guard
(`danger_run.py`: client lock, silent audio, scratch profile, private display; no Steam, never the real `~/Zomboid`). The spec is `spec/sim/player-danger.md` (DG rules) and
`spec/ui/body-and-moodles.md`; questions are in `spec/QUESTIONS.md` "DANGER-PROBE"; the queue task is "DANGER chain" in `docs/plans/agent-queue.md`. Goldens (not committed):
`.local/golden/danger_probes/<run>/` (`out.jsonl` for a server run, `mod_output.jsonl` and `result.json` for a client run). The client's Lua is 5.1: check every file with `luac5.1 -p`;
a Lua error in a `-debug` client freezes the world; god mode works only with `-debug` (`tests/oracle/zombie_crowd/README.md`). Reuses `crowd_lib.lua` of the crowd harness.

| Probe | Script | Command | Time |
|---|---|---|---|
| 1 I: 6,000 direct calls of the body-attack call per cell (sides, crawler, bat skill 0/3/5/10, Thick and Thin Skinned, order cell F, RearVulnerability, masks), the side test at 72 directions, the Pain statistic after an update | `d1_direct.lua` | `tests/oracle/danger/run_server.sh dp1_direct 27643 tests/oracle/danger/d1_direct.lua` | 30 s |
| 1 II: live landings (8 directions, 4 sides x 100, sleep, 1/2/3 real attackers with 1,000 direct calls per window) | `d1_live.lua` | `python3 tests/oracle/danger/danger_run.py NAME 'Pz.d1 = { blocks = { "dirs", "sides", "sleep", "multi" }, n = 100, dn = 8, reps = 4 }' --seconds 5400` | 40 min |
| 2 the player's defence at a landing, 13 cells | `d2_defend.lua` | `... danger_run.py NAME 'Pz.d2 = { n = 120, cells = { "hands", ... } }' --main d2_defend.lua` | about 2 h |
| 3 fatal cells and timelines (`dd`, `bleed`, `bite`, `slow`) | `d3_runs.lua` | `... danger_run.py NAME 'Pz.d3 = { tag = "x", mode = "dd", opt = 2, k = 3, speed = 3 }' --main d3_runs.lua --seconds 400` | 1 to 3 min each |
| 4 body health terms | `d4_terms.lua` | `run_server.sh dp4_terms 27649 tests/oracle/danger/d4_terms.lua` | 20 s |
| 5 infection: durations, Mortality 1, Transmission | `d5_infection.lua` | `run_server.sh dp5_inf 27647 tests/oracle/danger/d5_infection.lua` | 40 s |
| 5 infection on the bot: health curve, fake infection | `d5_bot.lua` | `run_server.sh dp5_bot 27648 tests/oracle/danger/d5_bot.lua` | 10 min |
| 6 UI pictures | `d6_ui.lua` | `... danger_run.py NAME 'Pz.d6 = { mode = "api" }' --main d6_ui.lua` | 3 min |

Reports: `d1_report.py` (direct calls), `d1_live_report.py` (live), `d45_report.py` (probes 4 and 5). Exploration scripts `d1_explore*.lua`, `d5_explore.lua` are kept as they were run.

Method facts that cost a run: `addZombiesInOutfit` returns an empty list on the sim server (no population), so attackers beyond one are measured on the client; a script-made
player does not accumulate hours survived, so the infection curve needs the connected bot; moving the world clock does not move the infection (it follows the character's hours);
a part's health drifts by 1e-4 per update on a restored body, so a landing is detected by a wound flag, never by a health change; the kind of a wound row must not be called `kind`
on the client (`Pz.log` overwrites it).

## Results in one place and what each run showed (2026-11-23)

Numbers and intervals: `spec/sim/player-danger.md` "Probe results" P1 to P5 and `spec/ui/body-and-moodles.md` section 6. Void runs: `.local/golden/danger_probes/VOID.txt`. Sessions in order of the run:
`d1_live` (d1_full), `d3_*`, `d2_full`, `d6b_*` and `d6c_health`, `d2b_reach` (`d2b_full` is the first, void reach run; its crawler cells are valid). Further runners: `run_d3.sh`, `run_d3_extra.sh`, `run_d3_extra2.sh`, `run_d2.sh`,
`run_d2b.sh`, `run_d2b2.sh`, `run_d6.sh` (god mode: void), `run_d6b.sh`, `run_d6c.sh`; `copy_goldens.sh` copies every client run to the golden folder. Server probes that read the infection need the connected bot (`d5_bot.lua`, `d5_bot2.lua`: 10 to 35 minutes: the bot's updates run at about 13 per second).
Two facts that decide a design: overall health = 100 minus the sum over the 17 parts of share x (100 - part health), the shares add to about 505, so a script that sets every part to h reads 100 - 5.05 (100 - h) (set 84 for about 19); and a god-mode body is not updated (every moodle reads 0).
