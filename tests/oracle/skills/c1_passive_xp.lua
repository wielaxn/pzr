-- c1 (client): experience that accrues by use. For each activity the script moves for DURATION seconds on the open field and logs, every
-- 5 seconds, the experience of the use-driven skills and of all the others (to see anything unexpected). Activities: stand, walk, run, sprint, sneak walk.
local M = Pz.lib("lib.lua")
M.quiet(false)
local p = Pz.player()
local C = M.CENTRE
local DURATION = 90
local LOG_EVERY = 300
local WATCH = { Perks.Sprinting, Perks.Lightfoot, Perks.Nimble, Perks.Sneak, Perks.Fitness, Perks.Strength, Perks.Agility }
local function xp_line(tag)
  local xp = p:getXp()
  local t = {}
  for _, perk in ipairs(WATCH) do t[tostring(perk)] = xp:getXP(perk) end
  local others = {}
  for i = 0, PerkFactory.PerkList:size() - 1 do
    local pk = PerkFactory.PerkList:get(i):getType()
    local v = xp:getXP(pk)
    if v ~= 0 and t[tostring(pk)] == nil then others[#others + 1] = tostring(pk) .. "=" .. v end
  end
  Pz.log({ ev = "xp", tag = tag, watch = t, others = table.concat(others, " "), endurance = p:getStats():get(CharacterStat.ENDURANCE) })
end
local function tap(key) Pz.key(key, true) Pz.wait(3) Pz.key(key, false) Pz.wait(40) end
local function shuttle(tag, gaitKeys)
  xp_line(tag .. "_start")
  local n0 = Pz.n()
  local next_log = LOG_EVERY
  local function keys(dir) local k = {} for _, x in ipairs(gaitKeys) do k[#k + 1] = x end for _, x in ipairs(dir) do k[#k + 1] = x end return k end
  while Pz.n() - n0 < DURATION * 60 do
    for _, dir in ipairs({ { "s", "d" }, { "w", "a" } }) do
      local a = keys(dir)
      M.hold(a, true)
      local leg0 = Pz.n()
      while Pz.n() - leg0 < 150 and Pz.n() - n0 < DURATION * 60 do
        Pz.wait(1)
        if (Pz.n() - n0) % 60 == 0 then p:getStats():set(CharacterStat.ENDURANCE, 1.0) end
        if Pz.n() - n0 >= next_log then xp_line(tag .. "_t" .. math.floor(next_log / 60)) next_log = next_log + LOG_EVERY end
      end
      M.release(a)
    end
  end
  xp_line(tag .. "_end")
end
local function endurance_up() p:getStats():set(CharacterStat.ENDURANCE, 1.0) end
Pz.tpHold(C.x, C.y, 0, 45)
Pz.wait(120)
xp_line("initial")
-- stand
local n0 = Pz.n()
while Pz.n() - n0 < 60 * 60 do Pz.wait(60) endurance_up() end
xp_line("stand_end")
Pz.tpHold(C.x, C.y, 0, 45) Pz.wait(60)
shuttle("walk", {})
shuttle("run", { "shift" })
shuttle("sprint", { "alt" })
tap("c")
shuttle("sneakwalk", {})
tap("c")
if not Pz.suite then Pz.done() end
