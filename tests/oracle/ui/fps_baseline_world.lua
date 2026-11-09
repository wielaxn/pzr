-- context: world
-- Frame and update rate in the world with the HUD, without the census wrappers: render ticks and game updates per wall second over ten seconds.
local updates, renders = 0, 0
local function onTick() updates = updates + 1 end
local function onRender() renders = renders + 1 end
Events.OnTick.Add(onTick)
Events.OnRenderTick.Add(onRender)
local t0 = P.ms()
P.waitMs(10000)
local t1 = P.ms()
Events.OnTick.Remove(onTick)
Events.OnRenderTick.Remove(onRender)
P.emit("fps_world", { updates = updates, renders = renders, ms = t1 - t0, updatesPerSecond = updates * 1000 / (t1 - t0), rendersPerSecond = renders * 1000 / (t1 - t0) })
