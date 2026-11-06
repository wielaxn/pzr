-- s10: which skill-related Lua tables and functions exist on the stock server (names only, then the values of data tables)
local ctx = ...
local function emit(label, v) ctx.emit({label = label, v = tostring(v)}) end
for _, name in ipairs({ "SkillBook", "ISReadABook", "ISFitnessAction", "ISCraftAction", "XpUpdate", "addXp", "Perks", "PerkFactory", "FitnessExercises", "MagazineXP", "getSpecificPlayer", "ISInventoryPaneContextMenu", "CharacterCreationMain", "CharacterCreationProfession", "BaseGameCharacterDetails", "MainCreationMethods", "ProfessionFactory", "TraitFactory", "ISPlayerStatsUI", "Skills", "SkillBookMagazine" }) do
  emit("global " .. name, type(_G[name]))
end
local function dump(name, t, depth)
  if type(t) ~= "table" or depth > 3 then return end
  local keys = {}
  for k, v in pairs(t) do keys[#keys + 1] = tostring(k) .. "=" .. (type(v) == "table" and "{table}" or tostring(v)) end
  table.sort(keys)
  emit("table " .. name, table.concat(keys, ", "))
end
if type(SkillBook) == "table" then
  dump("SkillBook", SkillBook, 1)
  local names = {}
  for k, v in pairs(SkillBook) do names[#names + 1] = k end
  table.sort(names)
  for _, k in ipairs(names) do dump("SkillBook." .. tostring(k), SkillBook[k], 2) end
end
if type(FitnessExercises) == "table" then dump("FitnessExercises", FitnessExercises, 1) end
ctx.emit({kind = "end"})
