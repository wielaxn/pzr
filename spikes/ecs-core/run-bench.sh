#!/bin/zsh
# Usage: run-bench.sh <label>
# Runs both benchmark binaries three times each, one after the other, and writes results/<label>/*.txt with the
# date, the load average and the number of stock game processes seen at the start and the end of each run.
cd "${0:A:h}" || exit 1
D=results/$1; mkdir -p $D
for i in 1 2 3; do
	for b in bench_store bench_sched; do
		{ echo "run $i of $b, started $(date -Is), load $(cut -d' ' -f1-3 /proc/loadavg), stock game processes $(pgrep -fc '[P]rojectZomboid64|zombie/network/Game[S]erver')"
		  ./target/release/$b
		  echo "finished $(date -Is), load $(cut -d' ' -f1-3 /proc/loadavg), stock game processes $(pgrep -fc '[P]rojectZomboid64|zombie/network/Game[S]erver')"
		} > $D/${b}_run$i.txt 2>&1
	done
done
echo all done > $D/DONE
