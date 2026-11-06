-- Lua speed probe for the stock dedicated server (roadmap step 2.7 follow-up, "Kahlua-class interpreter measured").
-- Written for this project. Run it with the explore scenario:
--   python3 tools/oracle/run.py --scenario explore --probe-lua tests/oracle/lua_speed/server_bench.lua --timeout 900
-- It runs inside the server's own Lua interpreter on the game thread, in ONE process, and times plain workloads with the
-- game's clock (getTimestampMs, 1 ms resolution). A tick is timed in batches large enough that the clock step is under
-- 0.5 percent of the batch. Warm-up batches are excluded as in step 2.7. Each pass runs every workload for ROUNDS batches;
-- PASSES passes show whether the Java side is still warming up (round means are written out, nothing is hidden).
-- Memory: collectgarbage("count") is the whole Java heap in use (KB) on this server, so allocation per tick is the heap
-- growth over a window with no collection in it (a window that shows a drop is discarded and counted).
local emit = ...
local clock = getTimestampMs
local WORKLOADS = {}

local function arg(name, default)
  local v = rawget(_G, "PZR_SPEED_" .. name)
  return v or default
end
local PASSES = arg("PASSES", 8)
local ROUNDS = arg("ROUNDS", 10)
local MIN_BATCH_MS = arg("MIN_BATCH_MS", 200)
local WARM_MS = arg("WARM_MS", 4000)
local ONLY = arg("ONLY", nil)

-- Workload sources. micro_pure is the text of defs.micro_pure of spikes/lua-load/src/workloads.lua.in, with one added
-- line at the end of the tick (the return of the accumulated value, for the validity check).
WORKLOADS.micro_pure = function()
  local Vec = {}
  Vec.__index = Vec
  function Vec.new(x, y) return setmetatable({ x = x, y = y }, Vec) end
  function Vec:add(o) return Vec.new(self.x + o.x, self.y + o.y) end
  function Vec:len2() return self.x * self.x + self.y * self.y end
  local names = {}
  for i = 1, 64 do names[i] = "item" .. i end
  local acc = 0
  return function()
    local t = {}
    for i = 1, 200 do t[i] = { id = i, name = names[(i % 64) + 1], v = i * 0.5 } end
    local s = 0
    for i = 1, #t do s = s + t[i].v end
    local parts = {}
    for i = 1, 40 do parts[#parts + 1] = string.format("%s:%d", t[i].name, i) end
    local joined = table.concat(parts, ",")
    local n = 0
    for w in string.gmatch(joined, "item%d+") do n = n + #w end
    local v = Vec.new(0, 0)
    for i = 1, 100 do v = v:add(Vec.new(i, 1)) end
    local counter = 0
    local function bump() counter = counter + 1 return counter end
    for i = 1, 100 do bump() end
    local keyed = {}
    for i = 1, 50 do keyed["k" .. i] = i end
    local sum = 0
    for _, val in pairs(keyed) do sum = sum + val end
    acc = acc + s + n + v:len2() + counter + sum
    return acc
  end
end

-- micro_bridge: the loop of defs.micro_bridge (1000 iterations of two numeric getters and one boolean getter, then 200
-- setter calls), against real game objects instead of the spike's fake userdata: a Vector2 for the numbers and an
-- ArrayList for the boolean. Every call crosses the game's real Lua-to-Java reflection bridge.
WORKLOADS.micro_bridge_java = function()
  local o = Vector2.new(2.5, 1.5)
  local l = ArrayList.new()
  return function()
    local s = 0
    for i = 1, 1000 do
      s = s + o:getX() + o:getY()
      if l:isEmpty() then s = s + 1 end
    end
    for i = 1, 200 do o:setX(i) end
    return s
  end
end

local function median(t)
  local c = {}
  for i = 1, #t do c[i] = t[i] end
  table.sort(c)
  local n = #c
  if n == 0 then return 0 end
  if n % 2 == 1 then return c[(n + 1) / 2] end
  return (c[n / 2] + c[n / 2 + 1]) / 2
end

local function runTicks(f, n)
  local r
  for _ = 1, n do r = f() end
  return r
end

-- Warm up for WARM_MS and find the batch size that takes at least MIN_BATCH_MS.
local function calibrate(f)
  local t0 = clock()
  local ticks = 0
  while clock() - t0 < WARM_MS do runTicks(f, 20) ticks = ticks + 20 end
  local per = (clock() - t0) / ticks
  local batch = math.max(10, math.ceil(MIN_BATCH_MS / per))
  return batch, ticks, per
end

local function heapKb() return collectgarbage("count") end

-- Allocation per tick: heap growth over windows of ticks, discarding any window in which the heap shrank (a collection).
local function allocPerTick(f, batch)
  local grow, dropped = {}, 0
  for _ = 1, 12 do
    local h0 = heapKb()
    runTicks(f, batch)
    local h1 = heapKb()
    if h1 >= h0 then grow[#grow + 1] = (h1 - h0) * 1024 / batch else dropped = dropped + 1 end
  end
  return median(grow), #grow, dropped
end

emit(string.format('{"cfg":{"passes":%d,"rounds":%d,"min_batch_ms":%d,"warm_ms":%d},"clock":"getTimestampMs"}', PASSES, ROUNDS, MIN_BATCH_MS, WARM_MS))

local order = { "micro_pure", "micro_bridge_java" }
local fns, batches = {}, {}
for _, name in ipairs(order) do
  if not ONLY or ONLY == name then
    local f = WORKLOADS[name]()
    local batch, wticks, per = calibrate(f)
    fns[name], batches[name] = f, batch
    emit(string.format('{"workload":"%s","kind":"warmup","warm_ticks":%d,"warm_mean_ms_per_tick":%.5f,"batch_ticks":%d}', name, wticks, per, batch))
  end
end

-- Validity: the value the tick returns must be a function of the tick count only (micro_pure: linear in ticks).
local function check(name, f)
  if name == "micro_pure" then
    local a = f(); local b = f(); local c = f()
    return (c - b) == (b - a) and (b - a) > 0, string.format("%.3f", b - a)
  end
  local a = f()
  return a == f(), tostring(a)
end

for pass = 1, PASSES do
  for _, name in ipairs(order) do
    local f = fns[name]
    if f then
      local batch = batches[name]
      local means = {}
      for r = 1, ROUNDS do
        local t0 = clock()
        runTicks(f, batch)
        local dt = clock() - t0
        means[r] = dt * 1000 / batch      -- microseconds per tick
      end
      local ok, val = check(name, f)
      emit(string.format('{"workload":"%s","kind":"pass","pass":%d,"batch_ticks":%d,"rounds":%d,"median_us":%.3f,"min_us":%.3f,"max_us":%.3f,"valid":%s,"checkval":"%s","round_us":[%s]}',
        name, pass, batch, ROUNDS, median(means), math.min(unpack(means)), math.max(unpack(means)), tostring(ok), val,
        (function() local s = {} for i = 1, #means do s[i] = string.format("%.2f", means[i]) end return table.concat(s, ",") end)()))
    end
  end
end

-- Memory: allocation per tick for each workload (heap growth, windows without a collection).
for _, name in ipairs(order) do
  local f = fns[name]
  if f then
    local a, used, dropped = allocPerTick(f, batches[name])
    emit(string.format('{"workload":"%s","kind":"alloc","bytes_per_tick":%.0f,"windows_used":%d,"windows_dropped":%d,"window_ticks":%d}', name, a, used, dropped, batches[name]))
  end
end
collectgarbage("collect")
emit(string.format('{"kind":"heap","after_collect_kb":%.0f}', heapKb()))
