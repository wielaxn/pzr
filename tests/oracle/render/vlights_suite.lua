-- Entry script of the vehicle light run (see vehicle_lights.lua): every state in its own thread, then done.
local P = Pz.lib("plib.lua")
P.quiet()
Pz.rec("vlights")
local tests = Pz.lib("vehicle_lights.lua")
P.sequence(tests)
Pz.done()
