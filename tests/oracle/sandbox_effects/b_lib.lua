-- b_lib: shared helpers of the part B sandbox effect probes (first file of a session; the others are joined after it).
-- Written for this project; the probes read private zombie fields by reflection (server in debug mode) and the names are not for specs.
local ctx = ...
local gt = getGameTime()
local so = getSandboxOptions()
local bot = ctx.player()
local function opt(name, v) so:getOptionByName(name):setValue(v) end
local function optget(name) return so:getOptionByName(name):getValue() end
local function try(label, fn)
  local ok, v = pcall(fn)
  ctx.emit({kind = "try", label = label, ok = ok, v = (type(v) == "number" or type(v) == "boolean") and v or tostring(v)})
  return ok, v
end
local last_breath = ctx.ms()
local function breathe() if ctx.ms() - last_breath > 250 then ctx.tick(1); last_breath = ctx.ms() end end
-- a fresh scenario player next to the bot (empty inventory, no traits)
local function newp()
  return IsoPlayer.new(getCell(), SurvivorFactory.CreateSurvivor(), bot:getX() + 3, bot:getY(), 0)
end
local function fieldOf(obj, name)
  local n = getNumClassFields(obj)
  for i = 0, n - 1 do
    local f = getClassField(obj, i)
    if f and tostring(f):find("%." .. name .. "$") then return getClassFieldVal(obj, f) end
  end
end
local function num(v) if v == nil then return nil end return tonumber(tostring(v)) end
ctx.emit({kind = "lib", bot = math.floor(bot:getX()) .. "," .. math.floor(bot:getY()), tod = gt:getTimeOfDay(), age_h = gt:getWorldAgeHours()})
