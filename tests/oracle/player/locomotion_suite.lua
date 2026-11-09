-- One client run of all the locomotion and collision probes of this folder (the client starts once; each part is a script of its own and also runs alone).
-- Run: python3 tools/oracle/resource_guard.py run --role motion -- python3 tools/oracle/client_motion.py --accept-tos --label player-loco --seconds 3300 --script tests/oracle/player/locomotion_suite.lua
Pz.suite = true
Pz.quick = true      -- the short form of the long parts (fewer gaits, directions and repeats); set false for the full run
for _, name in ipairs({ "locomotion_collide.lua", "locomotion_sneak.lua", "locomotion_trees.lua", "locomotion_stairs.lua", "locomotion_ground.lua", "locomotion_toggle.lua", "locomotion_walkto.lua", "locomotion_surfaces.lua", "locomotion_drunk.lua" }) do
	Pz.log({ ev = "suite_part", part = name })
	Pz.dofile(name)
end
Pz.suite = false
Pz.done()
