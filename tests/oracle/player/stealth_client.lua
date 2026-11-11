-- Player stealth in the stock client (spec/sim/player-stealth.md PH5 to PH10): the sight trial of senses3.lua with conditions that bring the spot chance under its cap:
-- night and a sneaking player, offsets around the cone edge, poor and normal sight. Zombies are removed when they notice (the player is never touched).
-- Run: python3 tools/oracle/resource_guard.py run --role motion -- python3 tools/oracle/client_motion.py --accept-tos --label player_stealth \
--   --script tests/oracle/player/stealth_client.lua --extra-lua tests/oracle/motion/senses3.lua --extra-lua tests/oracle/motion/lib.lua --seconds 3000
Pz.suite = true
Pz.sightCfg = {
    { sight = 2, hour = 0, god = false, stance = "stand", offsets = { 0, 90, 120, 150 }, distances = { 3, 6, 10, 15 }, seconds = 5 },
    { sight = 2, hour = 0, god = false, stance = "sneak", offsets = { 0, 90, 120, 150 }, distances = { 3, 6, 10, 15 }, seconds = 5 },
    { sight = 2, hour = 12, god = false, stance = "sneak", offsets = { 90, 110, 120, 150 }, distances = { 3, 6, 10 }, seconds = 5 },
    { sight = 2, hour = 12, god = false, stance = "stand", offsets = { 90, 110, 120, 150 }, distances = { 3, 6, 10 }, seconds = 5 },
}
Pz.dofile("senses3.lua")
Pz.log({ ev = "section_done", file = "senses3.lua (stealth conditions)" })
Pz.dofile("stealth_values.lua")
Pz.log({ ev = "section_done", file = "stealth_values.lua" })
Pz.done()
