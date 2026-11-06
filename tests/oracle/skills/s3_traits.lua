-- s3: what each of the 97 traits changes on a script-made player (library: s3_lib.lua, joined first)
local ctx = ...
local newp, full_snapshot, UPDATES = BAT.newp, BAT.full_snapshot, BAT.UPDATES
local PERKS = {}
for i = 0, PerkFactory.PerkList:size() - 1 do PERKS[#PERKS + 1] = PerkFactory.PerkList:get(i):getType() end
local function xp_factors(p)
  local out = {}
  local xp = p:getXp()
  for _, perk in ipairs(PERKS) do
    xp:setPerkBoost(perk, 1)
    local b = xp:getXP(perk)
    xp:AddXP(perk, 100, false, true, false)
    out[tostring(perk)] = xp:getXP(perk) - b
  end
  return out
end
local base_xp = xp_factors(newp())
local defs = CharacterTraitDefinition.getTraits()
for i = 0, defs:size() - 1 do
  local def = defs:get(i)
  local t = def:getType()
  local p = newp()
  p:getCharacterTraits():add(t)
  local has = p:hasTrait(t)
  local boostmap = tostring(p:getDescriptor():getXPBoostMap())
  local snap = full_snapshot(p, UPDATES)
  local diffs = BAT.diff(snap)
  local q = newp()
  q:getCharacterTraits():add(t)
  local xf = xp_factors(q)
  local xd = {}
  for k, v in pairs(xf) do if math.abs(v - base_xp[k]) > 1e-4 then xd[#xd + 1] = k .. "=" .. string.format("%.4f", v) end end
  table.sort(xd)
  ctx.emit({kind = "trait", trait = tostring(t), cost = def:getCost(), has = has, boostmap = boostmap, diffs = diffs, xp = table.concat(xd, " ")})
end
ctx.emit({kind = "end"})
