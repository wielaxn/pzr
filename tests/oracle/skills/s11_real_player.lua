-- s11: what makes the connected bot's player different from a script-made one for experience (the short additions and the events)
local ctx = ...
local function try(label, fn) local ok, v = pcall(fn) ctx.emit({label = label, ok = ok, v = tostring(v)}) return ok and v or nil end
local bot = ctx.player()
local p0 = bot
local made = IsoPlayer.new(getCell(), SurvivorFactory.CreateSurvivor(), p0:getX() + 3, p0:getY(), 0)
local P = { bot = bot, made = made }
local ev = {}
Events.AddXP.Add(function(pl, perk, amount) ev[#ev+1] = tostring(perk) .. ":" .. string.format("%.4g", amount) end)
Events.LevelPerk.Add(function(pl, perk, lvl, up) ev[#ev+1] = "L" .. lvl .. (up and "+" or "-") end)
local function take() local s = table.concat(ev, " ") ev = {} return s end
for _, who in ipairs({ "bot", "made" }) do
  local p = P[who]
  for _, fn in ipairs({ "isLocalPlayer", "getPlayerNum", "getOnlineID", "isRemote", "isAlive", "isDead", "isNPC" }) do
    try(who .. " " .. fn, function() return p[fn](p) end)
  end
  local xp = p:getXp()
  local C = Perks.Cooking
  take()
  try(who .. " 5-arg plain 100", function() local b = xp:getXP(C) xp:AddXP(C, 100, false, false, false) return xp:getXP(C) - b end)
  try(who .. " events", function() return take() end)
  try(who .. " 3-arg 100", function() local b = xp:getXP(C) xp:AddXP(C, 100) return xp:getXP(C) - b end)
  try(who .. " events 3-arg", function() return take() end)
  try(who .. " 3-arg true", function() local b = xp:getXP(C) xp:AddXP(C, 100, true) return xp:getXP(C) - b end)
  try(who .. " NoMultiplier", function() local b = xp:getXP(C) xp:AddXPNoMultiplier(C, 100) return xp:getXP(C) - b end)
  try(who .. " events nomult", function() return take() end)
  try(who .. " 4-arg", function() local b = xp:getXP(C) xp:AddXP(C, 100, false, true) return xp:getXP(C) - b end)
  try(who .. " global addXp", function() local b = xp:getXP(C) addXp(p, C, 100) return xp:getXP(C) - b end)
  try(who .. " events global addXp", function() return take() end)
  try(who .. " boosted 5-arg 100 (boost map " .. tostring(p:getDescriptor():getXPBoostMap()) .. ")", function() local b = xp:getXP(C) xp:AddXP(C, 100, false, true, false) return xp:getXP(C) - b end)
  try(who .. " boosted Fitness 100", function() local b = xp:getXP(Perks.Fitness) xp:AddXP(Perks.Fitness, 100, false, true, false) return xp:getXP(Perks.Fitness) - b end)
end
ctx.emit({kind = "end"})
