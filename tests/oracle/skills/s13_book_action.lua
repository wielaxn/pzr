-- s13: the shipped reading action is loaded on the server; run it on a script-made character and read what it leaves in the engine's stores
-- (black-box probe: the calls are ours, the action's own numbers are only read back)
local ctx = ...
local p0 = ctx.player()
local function newp() return IsoPlayer.new(getCell(), SurvivorFactory.CreateSurvivor(), p0:getX() + 3, p0:getY(), 0) end
local function try(label, fn) local ok, v = pcall(fn) ctx.emit({label = label, ok = ok, v = tostring(v)}) return ok and v or nil end
try("ISReadABook keys", function() local t = {} for k, v in pairs(ISReadABook) do t[#t + 1] = tostring(k) end table.sort(t) return table.concat(t, ",") end)
local function state(p, perk, book)
  local xp = p:getXp()
  return string.format("mult=%s map=%s pages=%s read=%s xp=%.2f", tostring(xp:getMultiplier(perk)), tostring(xp:getMultiplierMap()), tostring(p:getAlreadyReadPages(book:getFullType())), tostring(p:isLiteratureRead(book:getFullType())), xp:getXP(perk))
end
local cases = {
  { "Base.BookCarpentry1", Perks.Woodwork, 1, nil }, { "Base.BookCarpentry1", Perks.Woodwork, 0, nil }, { "Base.BookCarpentry1", Perks.Woodwork, 3, nil },
  { "Base.BookCarpentry2", Perks.Woodwork, 3, nil }, { "Base.BookCarpentry2", Perks.Woodwork, 3, "FAST_READER" }, { "Base.BookCarpentry2", Perks.Woodwork, 3, "SLOW_READER" },
  { "Base.BookCarpentry3", Perks.Woodwork, 5, nil }, { "Base.BookCarpentry5", Perks.Woodwork, 9, nil },
  { "Base.BookAiming1", Perks.Aiming, 1, nil }, { "Base.BookAiming3", Perks.Aiming, 5, nil }, { "Base.BookCooking1", Perks.Cooking, 1, nil },
}
for i, c in ipairs(cases) do
  local p = newp()
  p:setPerkLevelDebug(c[2], c[3])
  if c[4] then p:getCharacterTraits():add(CharacterTrait[c[4]]) end
  local book = instanceItem(c[1])
  if book then
    p:getInventory():AddItem(book)
    local label = c[1] .. " lvl " .. c[3] .. " " .. tostring(c[4])
    try(label .. " item", function() return string.format("pages=%s first=%s levels=%s max=%s", tostring(book:getNumberOfPages()), tostring(book:getLvlSkillTrained()), tostring(book:getNumLevelsTrained()), tostring(book:getMaxLevelTrained())) end)
    local action = try(label .. " new", function() return ISReadABook:new(p, book, 150) end)
    if action then
      try(label .. " isValid", function() return tostring(action:isValid()) end)
      try(label .. " start", function() action:start() return state(p, c[2], book) end)
      try(label .. " maxTime", function() return tostring(action.maxTime) .. " pagesPerMinute=" .. tostring(action.pagesPerMinute) .. " startPage=" .. tostring(action.startPage) .. " minutesPerPage=" .. tostring(action.minutesPerPage) end)
      try(label .. " perform", function() action:perform() return state(p, c[2], book) end)
    end
  else ctx.emit({label = c[1], v = "no such item"}) end
end
ctx.emit({kind = "end"})
