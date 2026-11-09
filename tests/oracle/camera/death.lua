-- Death: what the camera does after the player dies (god mode off). Run on its own: it ends the world's only player.
local C = Pz.lib("camlib.lua")
local M = Pz.lib("lib.lua")
M.quiet(true)
local CENTRE = M.CENTRE
local core = getCore()
local p = Pz.player()
Pz.tpHold(CENTRE.x, CENTRE.y, 0, 45)
Pz.wait(60)
core:doZoomScroll(0, -1) Pz.wait(120)
Pz.noGod = true
Pz.call(p, "setGodMod", false)
Pz.set("ZombieConfig.PopulationMultiplier", 0)
Pz.wait(10)
C.on("x_alive") Pz.wait(60) C.off()
C.on("x_death")
Pz.wait(30)
Pz.log({ ev = "kill" })
p:setHealth(0)
Pz.call(p, "Kill", nil)
Pz.wait(600)
Pz.log({ ev = "after_death", dead = p:isDead(), x = p:getX(), y = p:getY() })
-- a scroll and a walk key after death
core:doZoomScroll(0, 1)
Pz.wait(240)
C.off()
if not Pz.suite then Pz.done() end
