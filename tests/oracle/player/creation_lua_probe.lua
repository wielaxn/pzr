-- F1 probe 2: the shipped creation-screen Lua run on the dedicated server with plain tables as "self":
-- the point balance, the negative-trait penalty, and the random default outfit. Reports require errors instead of failing.
local ctx = ...
local p0 = ctx.player()
local function try(label, fn)
  local ok, v = pcall(fn)
  ctx.emit({ label = label, ok = ok, v = (type(v) == "number" or type(v) == "boolean") and v or tostring(v) })
  return ok and v or nil
end
try("require profession screen", function() require("OptionScreens/CharacterCreationProfession") return "ok" end)
try("require main screen", function() require("OptionScreens/CharacterCreationMain") return "ok" end)
try("have CharacterCreationProfession", function() return tostring(CharacterCreationProfession ~= nil) .. " " .. tostring(CharacterCreationMain ~= nil) end)

-- points: mock selected list
local function mock(point_to_spend, cost, costs)
  local items = {}
  for _, c in ipairs(costs or {}) do items[#items+1] = { item = { getCost = function() return c end } } end
  return { pointToSpend = point_to_spend, cost = cost, listboxTraitSelected = { items = items } }
end
local opt = getSandboxOptions():getOptionByName("NegativeTraitsPenalty")
for pen = 1, 4 do
  opt:setValue(pen)
  for _, nneg in ipairs({ 0, 1, 2, 3, 4, 5, 6, 7, 8 }) do
    local costs = {}
    for i = 1, nneg do costs[#costs+1] = -2 end
    local self = mock(0, 8, costs)
    local r = try("points pen=" .. pen .. " neg=" .. nneg, function() return CharacterCreationProfession.PointToSpend(self) .. "/" .. CharacterCreationProfession.negativeTraitOffset(self) end)
  end
end
opt:setValue(1)

-- outfit: presence rate of each body location and item choice, default list and profession list
local function outfit_stats(prof_key, female, trials)
  local presence, picks = {}, {}
  for t = 1, trials do
    local desc = SurvivorFactory.CreateSurvivor()
    desc:setFemale(female)
    MainScreen = MainScreen or { instance = {} }
    MainScreen.instance.desc = desc
    local self = { clothingDebugCreated = false }
    local default = ClothingSelectionDefinitions.default
    CharacterCreationMain.dressWithDefinitions(self, female and default.Female or default.Male, true)
    local prof = ClothingSelectionDefinitions[prof_key]
    if prof then CharacterCreationMain.dressWithDefinitions(self, female and prof.Female or (prof.Male or prof.Female), false) end
    local worn = desc:getWornItems()
    for i = 0, worn:size() - 1 do
      local it = worn:getItemByIndex(i)
      if it then
        local loc = tostring(worn:getLocation(it))
        presence[loc] = (presence[loc] or 0) + 1
        local key = loc .. "=" .. it:getFullType()
        picks[key] = (picks[key] or 0) + 1
      end
    end
  end
  local pr, pk = {}, {}
  for k, v in pairs(presence) do pr[#pr+1] = k .. ":" .. v end
  for k, v in pairs(picks) do pk[#pk+1] = k .. ":" .. v end
  table.sort(pr) table.sort(pk)
  ctx.emit({ kind = "outfit", prof = prof_key, female = female, trials = trials, presence = table.concat(pr, " "), picks = table.concat(pk, " ") })
end
try("outfit default f", function() outfit_stats("default_only", true, 400) return "done" end)
try("outfit default m", function() outfit_stats("default_only", false, 400) return "done" end)
try("outfit police f", function() outfit_stats("policeofficer", true, 300) return "done" end)
try("outfit police m", function() outfit_stats("policeofficer", false, 300) return "done" end)
try("outfit chef m", function() outfit_stats("chef", false, 200) return "done" end)
-- names
try("random names", function()
  local t = {}
  for i = 1, 6 do local d = SurvivorFactory.CreateSurvivor() t[#t+1] = (d:isFemale() and "F " or "M ") .. d:getForename() .. " " .. d:getSurname() end
  return table.concat(t, "; ")
end)
ctx.emit({ kind = "end" })
