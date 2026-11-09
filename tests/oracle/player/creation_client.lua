-- F1 client script: the single-player start state of the default choices (unemployed, no trait), read before any move.
-- Run: python3 tools/oracle/resource_guard.py run --role motion -- python3 tools/oracle/client_motion.py --accept-tos --label pcreate --script tests/oracle/player/creation_client.lua
local p = Pz.player()
local function inv_list(c)
  local t = {}
  local items = c:getItems()
  for i = 0, items:size() - 1 do
    local it = items:get(i)
    local s = it:getFullType()
    if it:IsInventoryContainer() then s = s .. "[" .. inv_list(it:getInventory()) .. "]" end
    t[#t + 1] = s
  end
  table.sort(t)
  return table.concat(t, ",")
end
local traits = {}
local list = p:getCharacterTraits():getKnownTraits()
for i = 0, list:size() - 1 do traits[#traits + 1] = tostring(list:get(i)) end
local perks = {}
for i = 0, PerkFactory.PerkList:size() - 1 do
  local pk = PerkFactory.PerkList:get(i)
  local lv = p:getPerkLevel(pk:getType())
  if lv ~= 0 then perks[#perks + 1] = tostring(pk:getType()) .. "=" .. lv end
end
local worn = {}
local w = p:getWornItems()
for i = 0, w:size() - 1 do local it = w:getItemByIndex(i) if it then worn[#worn + 1] = tostring(w:getLocation(it)) .. "=" .. it:getFullType() end end
local sq = p:getCurrentSquare()
Pz.log({ ev = "pcreate", x = p:getX(), y = p:getY(), z = p:getZ(), dir = tostring(p:getDir()), inroom = sq and sq:isInARoom() or false,
  roomsize = sq and sq:getRoomSize() or -1, traits = table.concat(traits, ","), perks = table.concat(perks, " "), inv = inv_list(p:getInventory()),
  worn = table.concat(worn, ","), weight = p:getNutrition():getWeight(), maxw = p:getMaxWeight(), profession = tostring(p:getDescriptor():getCharacterProfession()),
  forename = p:getDescriptor():getForename(), surname = p:getDescriptor():getSurname(), female = p:isFemale(), nrecipes = p:getKnownRecipes():size() })
Pz.done()
