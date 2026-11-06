-- Reset module: the climate manager. Before every case all overrides and admin values go back off, then
-- setup.climate = {FLOAT_NAME: value} (for example {"TEMPERATURE": -5, "WIND_INTENSITY": 0.5}) forces those channels with the admin value, and
-- setup.climate_bool = {IS_SNOW: true}. The case names the climate manager "climate". Forced channels are in force after the
-- manager's next update (a case calls climate:update()).
-- It does nothing until a case uses the climate manager (setup.climate, setup.climate_bool or a step on the name "climate") and from
-- then on before every case, so the sets of cases that never use it call none of its API.
local in_use = false
local FLOAT_ID = {}
local tick_counter = 0
local function float_by_name(cm, name)
    if FLOAT_ID[name] == nil then
        for i = 0, cm:getFloatMax() - 1 do FLOAT_ID[cm:getClimateFloat(i):getName()] = i end
    end
    return cm:getClimateFloat(FLOAT_ID[name] or error("no climate float " .. tostring(name)))
end

table.insert(RESET, function(env, case)
    local setup = case.setup or {}
    local uses = setup.climate or setup.climate_bool or case_refers_to(case, "climate")
    if not (in_use or uses) then return end
    in_use = true
    local cm = getClimateManager()
    cm:resetOverrides(); cm:resetAdmin(); cm:resetModded()
    env.named.climate = cm
    for name, value in pairs(setup.climate or {}) do
        local f = float_by_name(cm, name)
        f:setEnableAdmin(true); f:setAdminValue(value)
    end
    for name, value in pairs(setup.climate_bool or {}) do
        for i = 0, cm:getBoolMax() - 1 do
            local b = cm:getClimateBool(i)
            if b:getName() == name then b:setEnableAdmin(true); b:setAdminValue(value) end
        end
    end
    if setup.climate or setup.climate_bool then
        -- the manager recomputes some channels (wind speed among them) only when the minute stamp has changed since its last update:
        -- move the clock to a minute no earlier case used, step it once and update the manager; the case sets its own clock after this hook
        local gt = getGameTime()
        tick_counter = tick_counter + 1
        gt:setTimeOfDay(1.0 + ((tick_counter * 7) % 1200) / 60.0)
        gt:update(false)
        cm:update()
    end
end)
