-- Automatic zoom: a zombie near and hunting the player (zoomed in), then with no zombie; aim pan indoors adds to the zoomed-in level.
local C = Pz.lib("camlib.lua")
local M = Pz.lib("lib.lua")
M.quiet(true)
local CENTRE = M.CENTRE
local core = getCore()
local p = Pz.player()
Pz.tpHold(CENTRE.x, CENTRE.y, 0, 45)
Pz.wait(60)
core:setAutoZoom(0, true)
Pz.wait(900)       -- settles at the zoomed-out level
-- a zombie 4 squares away that comes for the player
Pz.set("ZombieConfig.PopulationMultiplier", 0)
local z = M.zombie(CENTRE.x + 4, CENTRE.y, CENTRE.x, CENTRE.y)
Pz.log({ ev = "zombie_made", ok = z ~= nil })
C.on("az_zombie")
Pz.wait(600)
Pz.log({ ev = "zombie_state", targeted = p:isTargetedByZombie(), closest = p.closestZombie })
if z then M.removeZombie(z) end
Pz.clearZombies()
Pz.wait(900)
C.off()
-- indoors with the aim pan
Pz.tpHold(10771.5, 10168.5, 0, 90)
Pz.wait(900)
Pz.mouse(640, 360) Pz.wait(30)
C.on("az_in_aim")
Pz.mouse(1240, 360)
Pz.key("ctrl", true)
Pz.wait(600)
Pz.key("ctrl", false)
Pz.wait(600)
C.off()
Pz.mouse(640, 360)
core:setAutoZoom(0, false)
if not Pz.suite then Pz.done() end
