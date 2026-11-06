-- Suite: the attraction values around a building, what changes the footstep sound, shouting and busy zombies, then the actions (shouts, swings, shots,
-- doors, windows, thumps). Ordered by how much the spec needs each part: a script error ends the rest.
Pz.suite = true
Pz.dofile("attract_rooms.lua")
Pz.dofile("steps_extra.lua")
Pz.dofile("senses_extra.lua")
Pz.dofile("actions.lua")
