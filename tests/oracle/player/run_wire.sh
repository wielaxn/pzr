#!/bin/zsh
# F1: the multiplayer create-player path with a profession's boost map and granted traits sent as the stock client sends them.
# Each run: one server, one bot whose description carries the boosts (env PZR_BOT_BOOSTS) and whose trait list is the screen's list.
cd "$(dirname "$0")/../../.."
run() {  # label profession "boosts" traits...
  label=$1; prof=$2; boosts=$3; shift 3
  args=(); for t in "$@"; do args+=(--bot-trait "$t"); done
  PZR_BOT_BOOSTS="$boosts" flock /home/user/Desktop/horse/pzr/.local/player-oracle.lock python3 tools/oracle/resource_guard.py run --role player -- python3 tools/oracle/sim.py --script tests/oracle/skills/s2_bot_player.lua --id player_wire_$label --bot --fast-stop --port 27655 --bot-profession "$prof" "${args[@]}"
}
run carpenter_handy base:carpenter "Woodwork=4,Carving=1,SmallBlunt=1,Masonry=1,Maintenance=1" base:handy
run fitinstr_strong base:fitnessinstructor "Fitness=3,Sprinting=2,Strength=1" base:nutritionist2 base:strong
run burglar base:burglar "Lightfoot=2,Nimble=2,Sneak=2" base:burglar
