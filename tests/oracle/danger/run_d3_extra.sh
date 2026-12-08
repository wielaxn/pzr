#!/bin/zsh
# DANGER-PROBE-3 extra cells: the body's parts at low health (why the first runs died at once), the sprinter's slow factor with the zombie kept, repeats of the death timeline.
cd "$(dirname "$0")/../../.."
run() { python3 tests/oracle/danger/danger_run.py "$1" "Pz.d3 = { tag = \"$1\", $2 }" --main d3_runs.lua --seconds ${3:-420} | cut -c1-260; }
run d3_parts "mode = 'parts'" 300
run d3_slow_keep_a "mode = 'slow', speed = 1, keep = true" 400
run d3_slow_keep_b "mode = 'slow', speed = 1, keep = true" 400
run d3_dd_o1_crawl4_on "mode = 'dd', opt = 1, k = 4, crawlers = 4, speed = 3, crawlerdrag = true"
run d3_dd_o1_crawl4_off "mode = 'dd', opt = 1, k = 4, crawlers = 4, speed = 3, crawlerdrag = false"
run d3_dd_crawl1of3_on "mode = 'dd', opt = 2, k = 3, crawlers = 1, speed = 3, crawlerdrag = true"
run d3_dd_crawl1of3_off "mode = 'dd', opt = 2, k = 3, crawlers = 1, speed = 3, crawlerdrag = false"
