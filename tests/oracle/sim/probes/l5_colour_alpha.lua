-- L5: what the climate's colour objects hold besides red, green and blue: strings and converted colours at midnight, dawn, noon and dusk.
local ctx = ...
local gt = getGameTime()
local cm = getClimateManager()
local function probe(label, fn)
  local ok, v = pcall(fn)
  ctx.emit({tag = "p", label = label, ok = ok, v = tostring(v)})
end
for _, hour in ipairs({0.0, 5.5, 12.0, 20.0}) do
  gt:setTimeOfDay(hour)
  gt:update(false); cm:update(); gt:update(false); cm:update()
  local g = cm:getGlobalLight()
  probe("hour " .. hour .. " globalLight", function() return g end)
  probe("hour " .. hour .. " exterior", function() return g:getExterior() end)
  probe("hour " .. hour .. " exterior toColor alpha", function() return g:getExterior():toColor():getAlpha() end)
  probe("hour " .. hour .. " exterior toColor r", function() return g:getExterior():toColor():getR() end)
  probe("hour " .. hour .. " exterior getA", function() return g:getExterior():getA() end)
  probe("hour " .. hour .. " interior", function() return g:getInterior() end)
  probe("hour " .. hour .. " interior toColor alpha", function() return g:getInterior():toColor():getAlpha() end)
  probe("hour " .. hour .. " internal", function() return cm:getGlobalLightInternal() end)
  local c = cm:getClimateColor(ClimateManager.COLOR_GLOBAL_LIGHT)
  probe("hour " .. hour .. " climate colour final", function() return c:getFinalValue() end)
  probe("hour " .. hour .. " climate colour internal", function() return c:getInternalValue() end)
  probe("hour " .. hour .. " climate colour internal exterior", function() return c:getInternalValue():getExterior() end)
  probe("hour " .. hour .. " climate colour modded", function() return c:getModdedValue() end)
  probe("hour " .. hour .. " climate colour override enabled", function() return c:isEnableOverride() end)
end
ctx.emit({tag = "done"})
