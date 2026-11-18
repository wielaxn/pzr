-- ZC-RUN-3b (stock client, solo world; harness author; spec sim/zombie-catalogue.md ZC27): the sight batches of zc_run3.lua noticed the player only in the first batch of each option (all of its zombies within
-- 16 squares at option 1 and 8 squares at option 3 in the first ten updates, whatever the weather) and in no later batch, not even at 3 squares. This run separates the two: "arrive" = the player is put at the
-- place (from 40 squares away) and the zombies are made at once, as in the first batch; "still" = the player has stood at the place for 300 updates before the zombies are made, then 600 updates are watched.
-- The invulnerable flag does not keep the player alive (the flag reads false on every row of the runs): the body is restored before and after each batch, and a run is valid only with no dead-player row.
-- Tags sightb_<mode>_o<opt>_<weather>_r<n>, events sight_start, sight_notice, sight_end as in zc_run3.lua.
-- Run: python3 tools/oracle/resource_guard.py run --role motion -- python3 tools/oracle/client_motion.py --accept-tos --label zc_run3b --script tests/oracle/motion/zc_run3b.lua --seconds 1800
-- Report: python3 tests/oracle/motion/zc_run3_report.py .local/motion/<run>/mod_output.jsonl (the sight section)
local SMOKE = false
local function N(full, smoke) if SMOKE then return smoke end return full end
local M = Pz.lib("lib.lua")
M.quiet(false)
M.holdHour(12)
Pz.zevery = nil
local p = Pz.player()
local C = M.CENTRE
Pz.call(p, "setGodMod", true)
Pz.set("ZombieLore.Speed", 3)
Pz.set("ZombieLore.Hearing", 3)

local function setWeather(rain, fog)
    local cm = getClimateManager()
    local pr = cm:getClimateFloat(ClimateManager.FLOAT_PRECIPITATION_INTENSITY)
    local fg = cm:getClimateFloat(ClimateManager.FLOAT_FOG_INTENSITY)
    pr:setEnableAdmin(true) pr:setAdminValue(rain)
    fg:setEnableAdmin(true) fg:setAdminValue(fog)
end
local function clearWeather()
    local cm = getClimateManager()
    cm:getClimateFloat(ClimateManager.FLOAT_PRECIPITATION_INTENSITY):setEnableAdmin(false)
    cm:getClimateFloat(ClimateManager.FLOAT_FOG_INTENSITY):setEnableAdmin(false)
end
local function makeZombie(x, y, fx, fy)
    local list = addZombiesInOutfit(x, y, 0, 1, "Generic01", 0, false, false, false, false, false, false, 1.0)
    local z = list and list:size() > 0 and list:get(0) or nil
    if z then
        Pz.call(z, "setX", x) Pz.call(z, "setY", y) Pz.call(z, "setLx", x) Pz.call(z, "setLy", y) Pz.call(z, "setNextX", x) Pz.call(z, "setNextY", y)
        Pz.call(z, "setForwardDirection", Vector2.new(fx, fy))
    end
    return z
end
local function restoreBody()
    Pz.call(p:getBodyDamage(), "RestoreToFullHealth")
    Pz.call(p, "setHealth", 1.0)
    Pz.call(p:getStats(), "set", CharacterStat.PANIC, 0)
end
local function waitUpright()
    local k = 0
    while not M.upright() and k < 900 do Pz.wait(1) k = k + 1 end
end
local WEATHER = { clear = { 0, 0 }, rain = { 1.0, 0 }, fog = { 0, 1.0 }, rainfog = { 1.0, 1.0 } }
local DISTANCES = { [1] = { 12, 16, 20, 24, 28, 32 }, [3] = { 3, 4, 5, 6, 7, 8, 10, 12 } }
local PX, PY = C.x, C.y - 17

local function batch(tag, mode, opt, weather)
    restoreBody()
    waitUpright()
    clearWeather()
    local w = WEATHER[weather]
    if w[1] > 0 or w[2] > 0 then setWeather(w[1], w[2]) end
    Pz.set("ZombieLore.Sight", opt)
    if mode == "arrive" then
        Pz.tpHold(C.x, C.y + 20, 0, 60)
        Pz.wait(60)
    end
    Pz.tpHold(PX, PY, 0, 45)
    Pz.call(p, "setForwardDirection", Vector2.new(0, 1))
    Pz.wait(mode == "arrive" and 5 or 300)
    local ds, zs = DISTANCES[opt], {}
    for i, d in ipairs(ds) do
        local z = makeZombie(PX + ((i % 2 == 0) and 0.6 or -0.6), PY + d, 0, -1)
        if z then zs[#zs + 1] = z end
    end
    Pz.zevery = 6
    Pz.zcompact = true
    Pz.track(zs)
    Pz.rec(tag)
    local cm = getClimateManager()
    Pz.log({ ev = "sight_start", tag = tag, mode = mode, option = opt, weather = weather, rain = cm:getRainIntensity(), fog = cm:getFogIntensity(), n = #zs, ds = ds })
    local noticed = {}
    for t = 1, mode == "arrive" and N(90, 40) or N(600, 120) do
        Pz.wait(1)
        for i, z in ipairs(zs) do
            if not noticed[i] and Pz.call(z, "getTarget") ~= nil then
                noticed[i] = Pz.n()
                Pz.log({ ev = "sight_notice", tag = tag, d = ds[i], t = t, dist = M.dist(p, z:getX(), z:getY()), state = Pz.call(z, "getCurrentStateName") })
            end
        end
    end
    local out = {}
    for i = 1, #ds do out[#out + 1] = noticed[i] and 1 or 0 end
    Pz.log({ ev = "sight_end", tag = tag, mode = mode, option = opt, weather = weather, ds = ds, noticed = out })
    Pz.rec(nil)
    Pz.zevery = nil
    Pz.zcompact = false
    Pz.track({})
    for _, z in ipairs(zs) do M.removeZombie(z) end
    Pz.wait(30)
    restoreBody()
    waitUpright()
end

for rep = 1, N(4, 1) do
    for _, opt in ipairs({ 1, 3 }) do
        for _, weather in ipairs({ "clear", "rain", "fog", "rainfog" }) do
            if not SMOKE or weather == "clear" then batch("sightb_arrive_o" .. opt .. "_" .. weather .. "_r" .. rep, "arrive", opt, weather) end
        end
    end
end
for rep = 1, N(4, 1) do
    for _, opt in ipairs({ 1, 3 }) do batch("sightb_still_o" .. opt .. "_clear_r" .. rep, "still", opt, "clear") end
end
clearWeather()
Pz.set("ZombieLore.Sight", 2)
Pz.set("ZombieLore.Hearing", 2)
Pz.log({ ev = "run3b_done" })
if not Pz.suite then Pz.done() end
