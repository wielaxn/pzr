local ctx = ...
local p0 = ctx.player()
local p = IsoPlayer.new(getCell(), SurvivorFactory.CreateSurvivor(), p0:getX() + 3, p0:getY(), 0)
local th = p:getBodyDamage():getThermoregulator()
local function row(tag) ctx.emit({tag = tag, fat = string.format("%.17g", th:getFatigueMultiplier()), fluid = string.format("%.17g", th:getFluidsMultiplier())}) end
row("before")
for i = 1, 5 do p:update() row("after " .. i) end
