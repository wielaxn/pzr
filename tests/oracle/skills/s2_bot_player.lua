-- s2: what the server holds for the connected player right after creation (profession and traits chosen at creation)
local ctx = ...
local p = ctx.player()
local function perks()
  local t = {}
  for i = 0, PerkFactory.PerkList:size() - 1 do
    local pk = PerkFactory.PerkList:get(i)
    t[#t+1] = tostring(pk:getType()) .. "=" .. p:getPerkLevel(pk:getType()) .. "/" .. p:getXp():getXP(pk:getType())
  end
  return table.concat(t, " ")
end
local traits = {}
local list = p:getCharacterTraits():getKnownTraits()
for i = 0, list:size() - 1 do traits[#traits+1] = tostring(list:get(i)) end
ctx.emit({kind = "bot", profession = tostring(p:getDescriptor():getCharacterProfession()), traits = table.concat(traits, ","), boost = tostring(p:getDescriptor():getXPBoostMap()), perks = perks(),
  weight = p:getMaxWeight(), hunger = p:getStats():get(CharacterStat.HUNGER)})
ctx.emit({kind = "end"})
