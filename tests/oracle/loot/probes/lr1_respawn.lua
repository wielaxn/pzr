-- lr1: loot respawn on the stock dedicated server (our own harness code; joined after items_wave/probes/lib.lua by run.sh).
-- Questions: which containers are refilled when HoursForLootRespawn is on (explored and looted flags, item count below the maximum,
-- zone type), when the refill happens against the world age, whether the old items stay, what the refilled amount looks like,
-- and what SeenHoursPreventLootRespawn does for the zone the bot stands in.
local function opt(n) return so:getOptionByName(n) end
local function rd(f) local ok, v = pcall(f); if ok then return v end return "ERR" end
local RADIUS = 55
local GROUPS = {
  "empty_looted",        -- all items removed, looted flag set: expected refill
  "empty_notlooted",     -- all items removed, looted flag clear: expected no refill
  "kept_looted",         -- items kept, looted flag set: refill while the count is below the maximum
  "empty_looted_unexpl", -- all items removed, looted flag set, explored flag cleared: expected no refill
  "full_looted",         -- topped up with 6 stand-in items (above the default maximum 5), looted flag set: expected no refill
  "untouched",           -- nothing changed
}
local conts = {}
local function gather()
  conts = {}
  for x = px - RADIUS, px + RADIUS do for y = py - RADIUS, py + RADIUS do for z = 0, 1 do
    local sq = cell:getGridSquare(x, y, z)
    if sq then
      local objs = sq:getObjects()
      for i = 0, objs:size() - 1 do
        local o = objs:get(i)
        local okc, n = pcall(function() return o:getContainerCount() end)
        if okc and n and n > 0 and o:getContainer() ~= nil then
          local okobj = rd(function() return o:getObjectName() end)
          if okobj ~= "DeadBody" and okobj ~= "Thumpable" and okobj ~= "Compost" and okobj ~= "IsoDeadBody" then
            for c = 0, n - 1 do
              local cont = o:getContainerByIndex(c)
              local room = sq:getRoom()
              local zone = rd(function() return sq:getZone() end)
              conts[#conts + 1] = {cont=cont, x=x, y=y, z=z, ctype=cont:getType(), obj=okobj,
                room=room and rd(function() return room:getName() end) or "none",
                zone=(zone ~= "ERR" and zone ~= nil) and rd(function() return zone:getType() end) or "none",
                zname=(zone ~= "ERR" and zone ~= nil) and rd(function() return zone:getName() end) or "none"}
            end
          end
        end
      end
    end
  end end end
  return #conts
end
local function snap()
  local rows = {}
  for i, c in ipairs(conts) do
    rows[#rows + 1] = {i=i, n=c.cont:getItems():size(), ex=rd(function() return c.cont:isExplored() end), lo=rd(function() return c.cont:isHasBeenLooted() end)}
  end
  return rows
end
local function emit_state(tag, extra)
  local rows = snap()
  ctx.emit({kind="state", tag=tag, wa=gt:getWorldAgeHours(), rows=rows, extra=extra})
end
local function clear(cont)
  local items = cont:getItems()
  for k = items:size() - 1, 0, -1 do cont:Remove(items:get(k)) end
end
local function prepare(tag)
  -- assign groups round robin and put the containers into the group's state
  for i, c in ipairs(conts) do
    local g = GROUPS[(i % #GROUPS) + 1]
    c.group = g
    if g == "empty_looted" then clear(c.cont); c.cont:setHasBeenLooted(true); c.cont:setExplored(true)
    elseif g == "empty_notlooted" then clear(c.cont); c.cont:setHasBeenLooted(false); c.cont:setExplored(true)
    elseif g == "kept_looted" then c.cont:setHasBeenLooted(true); c.cont:setExplored(true)
    elseif g == "empty_looted_unexpl" then clear(c.cont); c.cont:setHasBeenLooted(true); c.cont:setExplored(false)
    elseif g == "full_looted" then
      c.cont:setHasBeenLooted(true); c.cont:setExplored(true)
      local need = 6 - c.cont:getItems():size()
      for k = 1, need do pcall(function() c.cont:AddItem(instanceItem("Base.Pen")) end) end
    end
  end
  local g = {}
  for i, c in ipairs(conts) do g[i] = {group=c.group, type=c.ctype, room=c.room, zone=c.zone, zname=c.zname, z=c.z, x=c.x, y=c.y} end
  ctx.emit({kind="groups", tag=tag, rows=g})
  emit_state(tag .. "_prepared")
end

local n = gather()
ctx.emit({kind="found", n=n, wa=gt:getWorldAgeHours(), bot={px, py}, opts={hours=opt("HoursForLootRespawn"):getValue(), maxitems=opt("MaxItemsForLootRespawn"):getValue(), seen=opt("SeenHoursPreventLootRespawn"):getValue(), constr=opt("ConstructionPreventsLootRespawn"):getValue()}})
emit_state("t0")

-- Phase A: option off, world age 100 h: nothing may change
opt("HoursForLootRespawn"):setValue(0)
setWorldAge(100)
prepare("A")
ctx.tick(30)
emit_state("A_after_off")

-- Phase B: option on (24 h), same age: the first update after enabling decides
opt("HoursForLootRespawn"):setValue(24)
opt("MaxItemsForLootRespawn"):setValue(5)
opt("SeenHoursPreventLootRespawn"):setValue(0)
ctx.tick(30)
emit_state("B_after_on_age100")

-- Phase C: same boundary (age 100 to 119.9: floor(age/24) = 4 stays 4): a second prepare must not respawn
prepare("C")
setWorldAge(119.5)
ctx.tick(30)
emit_state("C_age119p5")

-- Phase D: cross the boundary at age 120 (floor 5): respawn expected
setWorldAge(120.2)
ctx.tick(30)
emit_state("D_age120p2")

-- Phase E: prepare again, jump 48 h (two boundaries at once): one respawn pass
prepare("E")
setWorldAge(168.5)
ctx.tick(30)
emit_state("E_age168p5")

-- Phase F: maximum items 20: the full_looted group (6 items) is now below the maximum
prepare("F")
opt("MaxItemsForLootRespawn"):setValue(20)
setWorldAge(192.5)
ctx.tick(30)
emit_state("F_max20_age192p5")
opt("MaxItemsForLootRespawn"):setValue(5)

-- Phase G: SeenHoursPreventLootRespawn 1000: the zone the bot stands in was seen within the hours (also the zones around)
prepare("G")
opt("SeenHoursPreventLootRespawn"):setValue(1000)
setWorldAge(216.5)
ctx.tick(30)
emit_state("G_seen1000_age216p5")
opt("SeenHoursPreventLootRespawn"):setValue(0)

-- Phase H: interval 7 h: boundaries at floor(age/7)
prepare("H")
opt("HoursForLootRespawn"):setValue(7)
setWorldAge(231.5)
ctx.tick(30)
emit_state("H_h7_age231p5")

-- Phase I: ConstructionPreventsLootRespawn off (default on), zones have no construction: expect no change against the default
opt("ConstructionPreventsLootRespawn"):setValue(false)
prepare("I")
setWorldAge(252.5)
ctx.tick(30)
emit_state("I_constr_off_age252p5")
opt("ConstructionPreventsLootRespawn"):setValue(true)
opt("HoursForLootRespawn"):setValue(0)
ctx.emit({kind="done", wa=gt:getWorldAgeHours()})
