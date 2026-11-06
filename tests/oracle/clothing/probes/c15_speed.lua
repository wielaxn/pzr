-- c15: do the speed, discomfort, fall and stomp fields of clothing items change anything a player reports? Every clothing item with such a field is
-- worn (on top of black shoes, so the missing-shoe factor is out) and the player's readings are compared with the same player in shoes alone.
local _ok, _err = pcall(function()
local p
local function read()
  set_m(4.5); p:update()
  local base, run = p:calculateBaseSpeed(), p:getRunSpeedModifier()
  local disc = p:getClothingDiscomfortModifier()
  local st = p:getStats():get(CharacterStat.DISCOMFORT)
  return base, run, disc, st, p:getVariableFloat("WalkSpeed", -1), p:getVariableFloat("RunSpeed", -1)
end
p = newp(3); wear(p, "Base.Shoes_Black")
local b0 = {read()}
ctx.emit({kind = "speedbase", v = table.concat({b0[1], b0[2], b0[3], b0[4], b0[5], b0[6]}, " ")})
local all = getScriptManager():getAllItems()
local n, diff = 0, 0
for i = 0, all:size() - 1 do
  local sc = all:get(i)
  if tostring(sc:getItemType()) == "base:clothing" and tostring(sc:getBodyLocation()) ~= "base:shoes" then
    pcall(function()
      p = newp(3); wear(p, "Base.Shoes_Black")
      local it = wear(p, sc:getFullName())
      local rm, cm, ctf, dm, sp = it:getRunSpeedModifier(), it:getCombatSpeedModifier(), it:getChanceToFall(), it:getDiscomfortModifier(), it:getStompPower()
      if rm ~= 1 or cm ~= 1 then
        n = n + 1
        local r = {read()}
        local d = false
        for k = 1, 6 do if math.abs(r[k] - b0[k]) > 1e-6 then d = true end end
        if d then diff = diff + 1 end
        if d or n % 25 == 0 then ctx.emit({kind = "speeditem", full = sc:getFullName(), loc = tostring(sc:getBodyLocation()), run = rm, combat = cm, fall = ctf, disc = dm, stomp = sp, differs = tostring(d),
          v = table.concat({r[1], r[2], r[3], r[4], r[5], r[6]}, " ")}) end
      end
    end)
  end
end
ctx.emit({kind = "speedsummary", tested = n, differ = diff})
end)
if not _ok then ctx.emit({kind = "probe_error", file = "c15", err = tostring(_err)}) end
