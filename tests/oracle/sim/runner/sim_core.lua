-- Sim scenario runner, core: loads the cases file, runs each case, writes one result line per case.
-- Concatenated with the reset modules (reset_*.lua) by tools/oracle/sim.py. Case format: spec/sim/scenario-format.md.
-- A case is a list of steps; every step is a call of the Lua API, so the same runner can run on any engine that
-- provides the game's Lua API. Steps: call, set_clock, set_multiplier.
local ctx = ...
RESET = {}      -- per-case reset hooks, filled by the reset modules: function(env, case)
local gt = getGameTime()
local YIELD_EVERY_MS = 400    -- let the server run an update now and then, so the bot stays connected
local ORIGINAL = { rand = ZombRand, between = ZombRandBetween, float = ZombRandFloat }

-- ---------------------------------------------------------------- rolls
-- rng.mode "fixed": the Lua random functions return the listed values in turn (wrapping around), reduced into the asked range.
function install_rolls(rng)
    ZombRand, ZombRandBetween, ZombRandFloat = ORIGINAL.rand, ORIGINAL.between, ORIGINAL.float
    if not rng or rng.mode ~= "fixed" then return end
    local i = 0
    local function nextv() i = i + 1; return rng.values[(i - 1) % #rng.values + 1] end
    ZombRand = function(a, b) local v = nextv(); if b then return a + v % (b - a) end return v % a end
    ZombRandBetween = function(a, b) local v = nextv(); return a + v % (b - a) end
    ZombRandFloat = function(a, b) return a + (b - a) * nextv() end
end

-- ---------------------------------------------------------------- clock and update multiplier
-- time = {nights, hour}: world age is nights * 24 + (hour - 7, or hour + 17 before 07:00)
function set_clock(time)
    time = time or {}
    gt:setNightsSurvived(time.nights or 0)
    gt:setTimeOfDay(time.hour or 9.0)
end

-- Make the raw per-update multiplier (gt:getMultiplier()) equal to m, whatever the server's smoothed frame factor is now.
function set_multiplier(m)
    gt:setMultiplier(1.0)
    gt:setMultiplier(m / gt:getMultiplier())
    return gt:getMultiplier()       -- the value actually in force, within a float step of m
end

-- ---------------------------------------------------------------- sandbox options and day length
-- setup.sandbox = {Name = value}: set through the option objects (the Java side reads them there); every option touched is
-- put back to its first-seen value at the start of the next case. setup.minutes_per_day: the length of a game day.
local saved_options = {}
local DEFAULT_MINUTES_PER_DAY = gt:getMinutesPerDay()
function apply_sandbox(sandbox)
    for name, value in pairs(saved_options) do getSandboxOptions():getOptionByName(name):setValue(value) end
    for name, value in pairs(sandbox or {}) do
        local option = getSandboxOptions():getOptionByName(name)
        if option == nil then error("unknown sandbox option " .. name) end
        if saved_options[name] == nil then saved_options[name] = option:getValue() end
        option:setValue(value)
    end
end
-- setup.server = {Name = value}: server options (for example SleepNeeded, which makes a server reset fatigue), same handling
local saved_server = {}
function apply_server(options)
    for name, value in pairs(saved_server) do getServerOptions():getOptionByName(name):setValue(value) end
    for name, value in pairs(options or {}) do
        local option = getServerOptions():getOptionByName(name)
        if option == nil then error("unknown server option " .. name) end
        if saved_server[name] == nil then saved_server[name] = option:getValue() end
        option:setValue(value)
    end
end
function apply_day_length(minutes) gt:setMinutesPerDay(minutes or DEFAULT_MINUTES_PER_DAY) end

-- ---------------------------------------------------------------- arguments and names
local function resolve(env, a)
    if type(a) ~= "table" then return a end
    if a.ref then
        local v = env.named[a.ref]
        if v == nil then error("unknown name " .. tostring(a.ref)) end
        return v
    end
    if a.enum then
        local cls, member = string.match(a.enum, "^([%w_]+)%.([%w_]+)$")
        return _G[cls][member]
    end
    if a.null then return nil end
    return a
end

local function resolve_all(env, args)
    local out, n = {}, #(args or {})
    for i = 1, n do out[i] = resolve(env, args[i]) end
    return out, n
end

-- Does a case use the named object (a step "on" it or an argument that refers to it)? The reset modules for the clock's calendar and
-- for the climate manager ask this, so a run of cases that never touches them calls none of their API (a Lua surface without them
-- still runs the other case sets, and the stock runs of those sets are unchanged).
local function steps_refer_to(steps, name)
    for _, s in ipairs(steps or {}) do
        if s.on == name then return true end
        for _, a in ipairs(s.args or {}) do
            if type(a) == "table" and a.ref == name then return true end
        end
        if steps_refer_to(s.steps, name) then return true end
    end
    return false
end
function case_refers_to(case, name) return steps_refer_to(case.steps, name) end

local NIL = { __nil = true }          -- a read that returned nil keeps its place in the list and is written as null
local function jsonable(v)
    local tv = type(v)
    if tv == "number" or tv == "boolean" or tv == "string" then return v end
    if tv == "nil" then return NIL end
    return tostring(v)
end

local STEPS = {}
-- {"op":"call","on":"name"|"@Class","fn":"method","args":[...],"as":"saved name","read":true}
function STEPS.call(env, s)
    local args, n = resolve_all(env, s.args)
    local result
    if s.on == nil or s.on == "@" then
        result = _G[s.fn](unpack(args, 1, n))
    elseif string.sub(s.on, 1, 1) == "@" then
        result = _G[string.sub(s.on, 2)][s.fn](unpack(args, 1, n))
    else
        local target = resolve(env, { ref = s.on })
        result = target[s.fn](target, unpack(args, 1, n))
    end
    if s.as then env.named[s.as] = result end
    if s.read then env.reads[#env.reads + 1] = jsonable(result) end
end
-- {"op":"profession","id":"base:chef"}: the player's experience boosts become the profession's (a stock profession id)
function STEPS.profession(env, s)
    local defs = CharacterProfessionDefinition.getProfessions()
    for i = 0, defs:size() - 1 do
        if tostring(defs:get(i):getType()) == s.id then
            env.named.player:getDescriptor():setProfessionSkills(defs:get(i))
            return
        end
    end
    error("unknown profession " .. tostring(s.id))
end
-- Global Lua tables a case may change (a mod's way of tuning a constant): {"op":"set_table","table":"ZomboidGlobals","key":"HungerIncrease",
-- "value":0.00002} sets it, {"op":"scale_table",...,"factor":2} multiplies the value the case started with, {"op":"read_table","table":..,"key":..}
-- reads it (what the Lua side shows). set_table with "returns": true|false stores a function that returns that value instead of a number. Every key a case touched is put back to its first-seen value at the start of the next case.
local saved_table_keys = {}
local function table_of(name) return _G[name] or error("no global table " .. tostring(name)) end
local function remember(t, name, key)
    local id = name .. "." .. key
    if saved_table_keys[id] == nil then saved_table_keys[id] = { t = t, key = key, value = t[key] } end
end
function reset_tables()
    for _, saved in pairs(saved_table_keys) do saved.t[saved.key] = saved.value end
end
function STEPS.set_table(env, s)
    local t = table_of(s.table)
    remember(t, s.table, s.key)
    if s.returns ~= nil then
        local answer = s.returns
        t[s.key] = function() return answer end
    else
        t[s.key] = s.value
    end
end
function STEPS.scale_table(env, s)
    local t = table_of(s.table)
    remember(t, s.table, s.key)
    t[s.key] = t[s.key] * s.factor
end
function STEPS.read_table(env, s)
    env.reads[#env.reads + 1] = jsonable(table_of(s.table)[s.key])
end
function STEPS.set_clock(env, s) set_clock(s.time) end
function STEPS.set_multiplier(env, s) env.m_actual = set_multiplier(s.m) end
-- {"op":"repeat","n":100,"steps":[...]}: the same steps n times (an update loop)
function STEPS.repeat_(env, s) for _ = 1, s.n do for _, st in ipairs(s.steps) do STEPS[st.op](env, st) end end end
STEPS["repeat"] = STEPS.repeat_

local function run_case(env, case)
    install_rolls(case.setup and case.setup.rng)
    reset_tables()
    for _, hook in ipairs(RESET) do hook(env, case) end
    apply_sandbox(case.setup and case.setup.sandbox)
    apply_server(case.setup and case.setup.server)
    apply_day_length(case.setup and case.setup.minutes_per_day)
    set_clock(case.setup and case.setup.time)
    env.m_actual = nil
    if case.setup and case.setup.multiplier then env.m_actual = set_multiplier(case.setup.multiplier) end
    for _, step in ipairs(case.steps) do
        local fn = STEPS[step.op] or error("unknown op " .. tostring(step.op))
        fn(env, step)
    end
end

local function main()
    local lines = ctx.read_lines("pzr_sim_cases.lua")
    local cases = assert(loadstring(table.concat(lines, "\n")))()
    local p0 = ctx.player()
    local env = { named = {}, reads = {}, origin = { x = p0:getX(), y = p0:getY() } }
    local t0 = ctx.ms()
    local last_yield = t0
    for _, case in ipairs(cases) do
        if ctx.ms() - last_yield > YIELD_EVERY_MS then ctx.tick(1); last_yield = ctx.ms() end
        local repeats = case["repeat"] or 1
        local ok, err, all = true, nil, {}
        for r = 1, repeats do
            env.named, env.reads = {}, {}
            ok, err = pcall(run_case, env, case)
            all[r] = env.reads
            if not ok then break end
            if repeats > 1 and ctx.ms() - last_yield > YIELD_EVERY_MS then ctx.tick(1); last_yield = ctx.ms() end
        end
        ctx.emit({format = "pzr-sim-result/1", producer = "stock", id = case.id, ok = ok, reads = repeats > 1 and all or all[1], m = env.m_actual, error = (not ok) and tostring(err) or nil})
    end
    reset_tables()
    install_rolls(nil)
    apply_sandbox(nil)
    apply_server(nil)
    apply_day_length(nil)
    gt:setMultiplier(1.0)
    ctx.emit({kind = "summary", cases = #cases, ms = ctx.ms() - t0})
end
-- the reset modules and the extra steps are defined by files concatenated before this one's main(); run it last
SIM_MAIN = main
