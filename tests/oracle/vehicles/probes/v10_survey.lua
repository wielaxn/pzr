-- Vehicle spawn survey (spec/sim/vehicles.md S1 to S8). Data file pzr_veh_list.txt: one vehicle script name per line (module Base);
-- REPS spawns of each; one `spawn` line per spawn with the values the Lua API shows right after the spawn, and one `part` line per part of the first spawn.
local ctx = ...
local VL = loadstring(table.concat(ctx.read_lines("vlib.lua"), "\n"))()
local REPS = 6
local names = {}
for _, l in ipairs(ctx.read_lines("pzr_veh_list.txt")) do if l ~= "" and l:sub(1, 4) ~= "name" then names[#names + 1] = l:match("^[^\t]+") end end
local function cat(p) return p:getCategory() or "" end
for _, name in ipairs(names) do
  for rep = 1, REPS do
    local veh, k = VL.spawn(ctx, "Base." .. name)
    if not veh then ctx.emit({kind = "fail", name = name, rep = rep}) else
      local t = {kind = "spawn", name = name, rep = rep, k = k, mass = veh:getMass(), init = veh:getInitialMass(), eq = veh:getEngineQuality(), loud = veh:getEngineLoudness(),
        pow = veh:getEnginePower(), maxs = veh:getMaxSpeed(), bat = veh:getBatteryCharge(), gas = veh:getRemainingFuelPercentage(), keyid = veh:getKeyId(),
        keyspawned = veh:getKeySpawned(), alarmed = veh:isAlarmed(), good = veh:isGoodCar(), hot = veh:isHotwired(), trunklocked = veh:isTrunkLocked(), alllocked = veh:areAllDoorsLocked(),
        anylocked = veh:isAnyDoorLocked(), rust = veh:getRust(), hue = veh:getColorHue(), skin = veh:getSkinIndex(), seats = veh:getMaxPassengers(), state = tostring(veh:getEngineState()),
        parts = veh:getPartCount(), engine_ok = veh:isEngineWorking(), sirens = veh:hasSiren(), lightbar = veh:hasLightbar(), horn = veh:hasHorn(), heater = veh:getHeater() ~= nil,
        base_q = veh:getBaseQuality(), op = veh:isOperational(), drive = veh:isDriveable()}
      local conds, inst, doors, locked = {}, {}, 0, 0
      for i = 0, veh:getPartCount() - 1 do
        local p = veh:getPartByIndex(i)
        local item = p:getInventoryItem()
        local c = cat(p)
        conds[c] = conds[c] or {}
        conds[c][#conds[c] + 1] = p:getCondition()
        if item then inst[c] = (inst[c] or 0) + 1 end
        if rep == 1 then
          local cont = p:getItemContainer()
          local d = p:getDoor()
          ctx.emit({kind = "part", name = name, id = p:getId(), cat = c, cond = p:getCondition(), item = item and item:getFullType() or "", icond = item and item:getCondition() or -1,
            imax = item and item:getConditionMax() or -1, iweight = item and item:getWeight() or -1, cap = cont and cont:getCapacity() or -1, nitems = cont and cont:getItems():size() or -1,
            contweight = cont and cont:getContentsWeight() or -1, amt = p:getContainerContentAmount(), ccap = p:getContainerCapacity(), door = d ~= nil, locked = d and d:isLocked() or false,
            open = d and d:isOpen() or false, light = p:getLight() ~= nil, lightact = p:getLight() and p:getLight():getActive() or false, dur = p:getDurability(), seat = p:isSeat(),
            loud = p:getEngineLoudness(), model = p:getScriptPart() and p:getScriptPart():getModelCount() or -1})
        end
      end
      t.conds = conds t.inst = inst
      ctx.emit(t)
      VL.remove(veh)
    end
    if rep % 3 == 0 then ctx.tick(1) end
  end
end
