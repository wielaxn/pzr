-- F1 probe 3: the starting items the new-game event gives, per profession and trait, by firing the event on a script-made player.
local ctx = ...
local p0 = ctx.player()
local n = 0
local function newp(desc)
  n = n + 1
  return IsoPlayer.new(getCell(), desc, p0:getX() + 3, p0:getY() + (n % 7), 0)
end
local function inv_list(c)
  local t = {}
  local items = c:getItems()
  for i = 0, items:size() - 1 do
    local it = items:get(i)
    local s = it:getFullType()
    if it:IsInventoryContainer() then s = s .. "[" .. inv_list(it:getInventory()) .. "]" end
    t[#t+1] = s
  end
  table.sort(t)
  return table.concat(t, ",")
end
local function made(def_prof, traitdefs)
  local desc = SurvivorFactory.CreateSurvivor()
  if def_prof then desc:setProfessionSkills(def_prof) desc:setCharacterProfession(def_prof:getType()) end
  local list = ArrayList.new()
  for _, t in ipairs(traitdefs or {}) do list:add(t:getType()) end
  local p = newp(desc)
  p:applyTraits(list)
  return p
end
local function fire(p) triggerEvent("OnNewGame", p, nil) end
local profs = CharacterProfessionDefinition.getProfessions()
for i = 0, profs:size() - 1 do
  local def = profs:get(i)
  local counts = {}
  local first
  for t = 1, 8 do
    local p = made(def, {})
    fire(p)
    local s = inv_list(p:getInventory())
    first = first or s
    counts[s] = (counts[s] or 0) + 1
  end
  local variants = 0 for _ in pairs(counts) do variants = variants + 1 end
  ctx.emit({ kind = "items", prof = tostring(def:getType()), variants = variants, inv = first })
end
-- ID card type and key ring type over many unemployed characters
local passports, ids, rings = 0, 0, {}
local udef
for i = 0, profs:size() - 1 do if tostring(profs:get(i):getType()) == "base:unemployed" then udef = profs:get(i) end end
for t = 1, 400 do
  local p = made(udef, {})
  fire(p)
  if p:getInventory():containsType("Passport") then passports = passports + 1 end
  if p:getInventory():containsType("IDcard") then ids = ids + 1 end
  local all = p:getInventory():getAllType("KeyRing")
  local kr = inv_list(p:getInventory())
  for name in string.gmatch(kr, "(Base%.KeyRing[%w_]*)") do rings[name] = (rings[name] or 0) + 1 end
end
local rr = {}
for k, v in pairs(rings) do rr[#rr+1] = k .. ":" .. v end
table.sort(rr)
ctx.emit({ kind = "idcards", trials = 400, passports = passports, idcards = ids, rings = table.concat(rr, " ") })
-- starter kit option
local sb = getSandboxOptions():getOptionByName("StarterKit")
sb:setValue(true)
do local p = made(udef, {}) fire(p) ctx.emit({ kind = "starterkit", inv = inv_list(p:getInventory()), bag = tostring(p:getClothingItem_Back()) }) end
sb:setValue(false)
-- trait-dependent: speed demon ticket (1 percent), dog tag naming, trait key rings (1 percent special)
local tdefs = CharacterTraitDefinition.getTraits()
local sd
for i = 0, tdefs:size() - 1 do if tostring(tdefs:get(i):getType()) == "base:speeddemon" then sd = tdefs:get(i) end end
local tickets = 0
for t = 1, 400 do local p = made(udef, { sd }) fire(p) if p:getInventory():containsType("SpeedingTicket") then tickets = tickets + 1 end end
ctx.emit({ kind = "speeding", trials = 400, tickets = tickets })
-- name on cards
do local p = made(udef, {}) fire(p) local c = p:getInventory():getFirstType("IDcard") or p:getInventory():getFirstType("Passport")
  ctx.emit({ kind = "cardname", forename = p:getDescriptor():getForename(), surname = p:getDescriptor():getSurname(), card = c and c:getName() or "nil", ring = (function() local k = p:getInventory():getFirstTypeRecurse("KeyRing") return k and k:getName() or "nil" end)() }) end
ctx.emit({ kind = "end" })
