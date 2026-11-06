-- c3 (client): after the solo character was made, read the plain-valued fields of the creation screens (names and values; no source read) and the
-- character's state at the start: levels, experience, traits, boost map.
local p = Pz.player()
local ms = MainScreen and MainScreen.instance
local function dump(name, t)
  if type(t) ~= "table" then Pz.log({ ev = "dump", name = name, v = type(t) }) return end
  local out = {}
  for k, v in pairs(t) do
    local tv = type(v)
    if tv == "number" or tv == "boolean" or (tv == "string" and #v < 60) then out[#out + 1] = tostring(k) .. "=" .. tostring(v) end
  end
  table.sort(out)
  Pz.log({ ev = "dump", name = name, v = table.concat(out, ", ") })
end
if ms then
  dump("charCreationProfession", ms.charCreationProfession)
  dump("charCreationMain", ms.charCreationMain)
  if ms.charCreationProfession then
    for _, key in ipairs({ "listboxProf", "listboxTraitSelected", "listboxTrait", "listboxBadTrait", "listboxTraitSelectedBad" }) do dump("profession." .. key, ms.charCreationProfession[key]) end
  end
end
local xp = p:getXp()
local lv = {}
for i = 0, PerkFactory.PerkList:size() - 1 do
  local pk = PerkFactory.PerkList:get(i):getType()
  lv[#lv + 1] = tostring(pk) .. "=" .. p:getPerkLevel(pk) .. "/" .. xp:getXP(pk)
end
local traits = {}
local list = p:getCharacterTraits():getKnownTraits()
for i = 0, list:size() - 1 do traits[#traits + 1] = tostring(list:get(i)) end
Pz.log({ ev = "start_state", profession = tostring(p:getDescriptor():getCharacterProfession()), traits = table.concat(traits, ","), boost = tostring(p:getDescriptor():getXPBoostMap()), perks = table.concat(lv, " "), weight = p:getMaxWeight() })
if not Pz.suite then Pz.done() end
