#!/bin/zsh
# DANGER-PROBE-3 cells, one client session each (a fatal cell ends the player): the names say what each is. Run: tests/oracle/danger/run_d3.sh [SUBSTRING]
cd "$(dirname "$0")/../../.."
run() { # name, lua table body, seconds
  [[ -n "$ONLY" && "$1" != *"$ONLY"* ]] && return
  python3 tests/oracle/danger/danger_run.py "$1" "Pz.d3 = { tag = \"$1\", $2 }" --main d3_runs.lua --seconds ${3:-420} | cut -c1-260
}
ONLY=$1
run d3_bleed "mode = 'bleed'" 300
run d3_bite_a "mode = 'bite', hp = 12" 300
run d3_bite_b "mode = 'bite', hp = 12" 300
run d3_slow_a "mode = 'slow', speed = 1" 300
run d3_slow_b "mode = 'slow', speed = 1" 300
run d3_slow_shambler "mode = 'slow', speed = 3" 300
run d3_dd_nodrag_k3 "mode = 'dd', opt = 2, k = 3, speed = 3, dragdown = false"
run d3_dd_nodrag_k6 "mode = 'dd', opt = 2, k = 6, speed = 3, dragdown = false"
run d3_dd_crawl3_off "mode = 'dd', opt = 2, k = 3, crawlers = 3, speed = 3, crawlerdrag = false"
run d3_dd_crawl3_on "mode = 'dd', opt = 2, k = 3, crawlers = 3, speed = 3, crawlerdrag = true"
run d3_dd_crawl2of3_on "mode = 'dd', opt = 2, k = 3, crawlers = 2, speed = 3, crawlerdrag = true"
run d3_dd_crawl2of3_off "mode = 'dd', opt = 2, k = 3, crawlers = 2, speed = 3, crawlerdrag = false"
run d3_dd_sit_k3 "mode = 'dd', opt = 2, k = 3, speed = 3, sit = true"
run d3_dd_sit_k6 "mode = 'dd', opt = 2, k = 6, speed = 3, sit = true"
run d3_dd_remove_k3 "mode = 'dd', opt = 2, k = 3, speed = 3, remove_at_flag = true"
run d3_dd_ctrl_k3 "mode = 'dd', opt = 2, k = 3, speed = 3"
