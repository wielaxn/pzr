-- D1: what a character's death does on the server: events, hands, worn items, inventory, body, reanimation time per option.
local ctx = ...
local bot = ctx.player()
local log = {}
local function evt(name) return function(...) local a = {...}; local t = {}; for i, v in ipairs(a) do t[#t + 1] = tostring(v) end; log[#log + 1] = name .. "(" .. table.concat(t, ",") .. ")" end end
for _, n in ipairs({"OnCharacterDeath", "OnPlayerDeath", "OnDeadBodySpawn", "OnZombieDead", "OnPlayerGetDamage", "OnContainerUpdate", "onItemFall", "OnEquipPrimary", "OnEquipSecondary"}) do
  if Events[n] then Events[n].Add(evt(n)) else ctx.emit({tag = "no event", name = n}) end
end
local function fresh(dx)
  return IsoPlayer.new(getCell(), SurvivorFactory.CreateSurvivor(), bot:getX() + (dx or 3), bot:getY(), 0)
end
local function bodiesAt(p)
  local sq = getCell():getGridSquare(math.floor(p:getX()), math.floor(p:getY()), 0)
  local n = sq and sq:getStaticMovingObjects():size() or -1
  return sq, n
end
local function floorCount(sq)
  local c = 0
  if sq then local w = sq:getWorldObjects(); c = w:size() end
  return c
end

-- 1. sequence with items
local p = fresh(3)
local inv = p:getInventory()
local bat = instanceItem("Base.BaseballBat"); inv:AddItem(bat)
local axe = instanceItem("Base.Axe"); inv:AddItem(axe)
p:setPrimaryHandItem(bat)
p:setSecondaryHandItem(axe)
local shoes = instanceItem("Base.Shoes_Black"); inv:AddItem(shoes); p:setWornItem(shoes:getBodyLocation(), shoes)
local bag = instanceItem("Base.Bag_ALICEpack"); inv:AddItem(bag); p:setWornItem(bag:getBodyLocation(), bag)
bag:getInventory():AddItem(instanceItem("Base.Plank"))
inv:AddItem(instanceItem("Base.Hammer"))
local sq0 = getCell():getGridSquare(math.floor(p:getX()), math.floor(p:getY()), 0)
local before = {inv = inv:getItems():size(), worn = p:getWornItems():size(), floor = floorCount(sq0), bodies = sq0:getStaticMovingObjects():size()}
ctx.emit({tag = "before", v = before, dead = p:isDead(), health = p:getHealth(), bodyhealth = p:getBodyDamage():getHealth()})
log = {}
local ok, e = pcall(function() p:Kill(nil) end)
ctx.emit({tag = "after Kill", ok = ok, err = tostring(e), dead = p:isDead(), health = p:getHealth(), bodyhealth = p:getBodyDamage():getOverallBodyHealth(), events = table.concat(log, " | ")})
local sq, nb = bodiesAt(p)
ctx.emit({tag = "bodies after Kill", n = nb, floor = floorCount(sq), inv = p:getInventory():getItems():size(), primary = tostring(p:getPrimaryHandItem()), secondary = tostring(p:getSecondaryHandItem())})
log = {}
local ok2, e2 = pcall(function() p:die() end)
sq, nb = bodiesAt(p)
ctx.emit({tag = "after die", ok = ok2, err = tostring(e2), events = table.concat(log, " | "), bodies = nb, floor = floorCount(sq), inv = p:getInventory():getItems():size(),
  worn = p:getWornItems():size(), primary = tostring(p:getPrimaryHandItem()), secondary = tostring(p:getSecondaryHandItem())})
if nb > 0 then
  local b = sq:getStaticMovingObjects():get(nb - 1)
  local c = b:getContainer()
  ctx.emit({tag = "body", cls = tostring(b), wasZombie = b:isZombie(), reanimate = b:getReanimateTime(), items = c and c:getItems():size() or -1,
    worn = b:getWornItems() and b:getWornItems():size() or -1, explored = c and c:isExplored(), isPlayer = tostring(b:isPlayer())})
end

-- 2. reanimation time by option, infected player
local gt = getGameTime()
local opts = getSandboxOptions()
local function setopt(name, v) opts:getOptionByName(name):setValue(v) end
for transm = 1, 4 do
  for _, infected in ipairs({0, 1}) do
    for reanim = 1, 6 do
      if transm == 1 or reanim == 3 then
        setopt("ZombieLore.Transmission", transm); setopt("ZombieLore.Reanimate", reanim)
        local ds = {}
        local reps = (reanim == 3) and 12 or 4
        for i = 1, reps do
          local q = fresh(4 + (i % 5))
          if infected == 1 then q:getStats():set(CharacterStat.ZOMBIE_INFECTION, 50) end
          q:Kill(nil); q:die()
          local sqq, n = bodiesAt(q)
          if n > 0 then
            local bb = sqq:getStaticMovingObjects():get(n - 1)
            ds[#ds + 1] = string.format("%.5f", bb:getReanimateTime() - gt:getWorldAgeHours())
          else ds[#ds + 1] = "nobody" end
        end
        ctx.emit({tag = "reanimate", transmission = transm, infected = infected, reanimate_option = reanim, deltas_hours = table.concat(ds, ",")})
      end
    end
  end
end
setopt("ZombieLore.Transmission", 1); setopt("ZombieLore.Reanimate", 3)

-- 3. time survived string
local q = fresh(6)
for _, h in ipairs({0.01, 0.5, 1, 5, 24, 25, 48.5, 24 * 30, 24 * 30 + 3, 24 * 365, 24 * 400 + 7}) do
  q:setHoursSurvived(h)
  ctx.emit({tag = "survived", hours = h, text = gt:getTimeSurvived(q), death_string = gt:getDeathString(q)})
end
q:setZombieKills(0); ctx.emit({tag = "kills", n = 0, text = tostring(gt:getZombieKilledText(q))})
q:setZombieKills(1); ctx.emit({tag = "kills", n = 1, text = tostring(gt:getZombieKilledText(q))})
q:setZombieKills(7); ctx.emit({tag = "kills", n = 7, text = tostring(gt:getZombieKilledText(q))})
