-- shared helpers of the world-wave probes (first file of every session; the others are joined after it)
local ctx = ...
local cell = getCell()
local gt = getGameTime()
local so = getSandboxOptions()
local bot = ctx.player()
local px, py = math.floor(bot:getX()), math.floor(bot:getY())
local function try(label, fn)
  local ok, v = pcall(fn)
  ctx.emit({kind = "try", label = label, ok = ok, v = (type(v) == "number" or type(v) == "boolean") and v or tostring(v)})
  return ok, v
end
local function opt(name, v) local o = so:getOptionByName(name); o:setValue(v); pcall(function() so:applySettings() end) end
local function optget(name) return so:getOptionByName(name):getValue() end
local function setclock(age)
  local n = math.floor(age / 24)
  local h = age - 24 * n + 7
  if h >= 24 then h = h - 24 end
  gt:setNightsSurvived(n); gt:setTimeOfDay(h)
end
-- names of the functions an object offers to Lua (walks the metatable chain)
local function methods(o)
  local t = {}
  local function walk(tb, depth)
    if type(tb) ~= "table" or depth > 6 then return end
    for k, v in pairs(tb) do if type(k) == "string" and type(v) == "function" then t[k] = true end end
    local m2 = getmetatable(tb)
    if m2 and type(m2.__index) == "table" then walk(m2.__index, depth + 1) end
  end
  local mt = getmetatable(o)
  walk(mt and mt.__index, 0)
  local r = {}
  for k in pairs(t) do r[#r + 1] = k end
  table.sort(r)
  return table.concat(r, ",")
end
-- the function names of a methods() list that contain one of the words (plain text, separated by |)
local function filt(ms, words)
  local ws = {}
  for w in string.gmatch(words, "[^|]+") do ws[#ws + 1] = w end
  local r = {}
  for m in string.gmatch(ms, "[^,]+") do
    for _, w in ipairs(ws) do if string.find(m, w, 1, true) then r[#r + 1] = m; break end end
  end
  return table.concat(r, " ")
end
local function floorname(sq)
  local f = sq:getFloor()
  if not f then return "nofloor" end
  local ok, n = pcall(function() return f:getSprite():getName() end)
  return ok and tostring(n) or "?"
end
local function objnames(sq)
  local t, objs = {}, sq:getObjects()
  for i = 0, objs:size() - 1 do
    local o = objs:get(i)
    local ok, n = pcall(function() return o:getSprite() and o:getSprite():getName() or "nosprite" end)
    t[#t + 1] = tostring(o:getObjectName()) .. ":" .. (ok and tostring(n) or "?")
  end
  return table.concat(t, "|")
end
-- scatter of squares at least `gap` apart (Chebyshev), scanned in rings around the bot; `ok(sq)` filters
local function sites(gap, radius, ok, limit)
  local out = {}
  local function far(sq)
    for _, u in ipairs(out) do
      if math.abs(u:getX() - sq:getX()) < gap and math.abs(u:getY() - sq:getY()) < gap then return false end
    end
    return true
  end
  for r = 2, radius do
    for dx = -r, r do for dy = -r, r do
      if math.max(math.abs(dx), math.abs(dy)) == r and #out < (limit or 1000) then
        local sq = cell:getGridSquare(px + dx, py + dy, 0)
        if sq and ok(sq) and far(sq) then out[#out + 1] = sq end
      end
    end end
  end
  return out
end
-- run a part of a probe so that an error in it loses only that part (a yield inside is tested in w0)
local YIELD_OK = false  -- a yield inside pcall is an error in this driver (measured in ww1), so a section runs unprotected
local function section(name, fn)
  local ok, err = true, ""
  if YIELD_OK then ok, err = pcall(fn) else fn() end
  ctx.emit({kind = "section", name = name, ok = ok, err = ok and "" or tostring(err)})
  return ok
end
ctx.emit({kind = "lib", bot = px .. "," .. py})
