-- V15: canInstallPart / canUninstallPart matrix (spec/sim/vehicles.md M1 to M9). Data file pzr_veh_list.txt: vehicle script names (first column) to test, one per line.
local ctx = ...
local VL = loadstring(table.concat(ctx.read_lines("vlib.lua"), "\n"))()
local bot = ctx.player()
local TOOLS = {["base:wrench"] = "Base.Wrench", ["base:screwdriver"] = "Base.Screwdriver", ["base:lugwrench"] = "Base.LugWrench"}
local RECIPES = {"Basic Mechanics", "Intermediate Mechanics", "Advanced Mechanics"}
local known = IsoPlayer.new(getCell(), SurvivorFactory.CreateSurvivor(), bot:getX() + 2, bot:getY() + 2, 0)
local unknown = IsoPlayer.new(getCell(), SurvivorFactory.CreateSurvivor(), bot:getX() + 3, bot:getY() + 2, 0)
for _, r in ipairs(RECIPES) do pcall(function() known:learnRecipe(r) end) end
ctx.emit({kind = "recipes", known_basic = known:isRecipeActuallyKnown("Basic Mechanics"), unknown_basic = unknown:isRecipeActuallyKnown("Basic Mechanics")})

local function reqs(tbl)
  local r = {skill = 0, recipe = nil, items = {}, reqInst = {}, reqUninst = {}, door = tbl.door, empty = tbl.requireEmpty}
  if tbl.skills then r.skill = tonumber(tostring(tbl.skills):match("Mechanics:(%d+)")) or 0 end
  if tbl.recipes then r.recipe = tbl.recipes end
  if tbl.items then
    for _, it in ipairs(tbl.items) do r.items[#r.items + 1] = {tag = it.tags, type = it.type, equip = it.equip, count = it.count} end
  end
  if tbl.requireInstalled then for id in tostring(tbl.requireInstalled):gmatch("[^;]+") do r.reqInst[#r.reqInst + 1] = id end end
  if tbl.requireUninstalled then for id in tostring(tbl.requireUninstalled):gmatch("[^;]+") do r.reqUninst[#r.reqUninst + 1] = id end end
  return r
end
local function giveTools(ch, r, drop, unequipped)
  ch:getInventory():clear() ch:setPrimaryHandItem(nil) ch:setSecondaryHandItem(nil)
  for i, it in ipairs(r.items) do
    if i ~= drop then
      local ft = it.type or TOOLS[it.tag]
      local item = instanceItem(ft)
      ch:getInventory():AddItem(item)
      if not unequipped then
        if it.equip == "primary" then ch:setPrimaryHandItem(item) elseif it.equip == "secondary" then ch:setSecondaryHandItem(item) end
      end
    end
  end
end
local function ask(veh, ch, part, install)
  local ok, v
  if install then ok, v = pcall(function() return veh:canInstallPart(ch, part) end) else ok, v = pcall(function() return veh:canUninstallPart(ch, part) end) end
  if ok then return v and true or false end
  return "err"
end
local names = {}
for _, l in ipairs(ctx.read_lines("pzr_veh_list.txt")) do if l ~= "" and l:sub(1, 4) ~= "name" then names[#names + 1] = l:match("^[^\t]+") end end
for _, vname in ipairs(names) do
  local veh = VL.spawn(ctx, "Base." .. vname)
  ctx.tick(1)
  for i = 0, veh:getPartCount() - 1 do
    local p = veh:getPartByIndex(i)
    for _, mode in ipairs({"uninstall", "install"}) do
      local tbl = p:getTable(mode)
      if tbl then
        local r = reqs(tbl)
        local saved = p:getInventoryItem()
        local function setup(install)
          if install then if saved then p:setInventoryItem(nil) end
          else if not saved and p:getScriptPart() then p:setInventoryItem(saved) end end
        end
        local install = (mode == "install")
        if (install and saved) or ((not install) and saved) then
          local function run(tag, ch, skill, drop, unequipped, door, prereq)
            ch:setPerkLevelDebug(Perks.Mechanics, skill)
            giveTools(ch, r, drop, unequipped)
            if install and saved then p:setInventoryItem(nil) end
            if install then
              local ityp = p:getItemType()
              if ityp and ityp:size() > 0 and tag ~= "no_part_item" then ch:getInventory():AddItem(instanceItem(ityp:get(0))) end
            end
            local changed = {}
            if prereq then
              for _, id in ipairs(r.reqUninst) do local q = veh:getPartById(id) if q and q:getInventoryItem() then changed[#changed + 1] = {q, q:getInventoryItem()} q:setInventoryItem(nil) end end
            end
            local doorpart, doorstate
            if r.door and veh:getPartById(r.door) and veh:getPartById(r.door):getDoor() then doorpart = veh:getPartById(r.door):getDoor() doorstate = doorpart:isOpen() doorpart:setOpen(door) end
            local res = ask(veh, ch, p, install)
            ctx.emit({kind = "can", veh = vname, part = p:getId(), mode = mode, state = tag, skill = skill, need = r.skill, recipe = r.recipe or "", nitems = #r.items, res = res,
              reqInst = table.concat(r.reqInst, ","), reqUninst = table.concat(r.reqUninst, ","), door = r.door or "", empty = r.empty or "", prereq = prereq and true or false})
            if doorpart then doorpart:setOpen(doorstate) end
            for _, c in ipairs(changed) do c[1]:setInventoryItem(c[2]) end
            if install and saved then p:setInventoryItem(saved) end
          end
          local ch = r.recipe and known or known
          run("full", known, r.skill, 0, false, true, false)
          run("full_prereq", known, r.skill, 0, false, true, true)
          run("full_door_closed", known, r.skill, 0, false, false, true)
          run("skill_minus1", known, math.max(r.skill - 1, 0), 0, false, true, true)
          run("skill_10", known, 10, 0, false, true, true)
          run("no_recipe", unknown, r.skill, 0, false, true, true)
          for k = 1, #r.items do run("no_tool" .. k, known, r.skill, k, false, true, true) end
          run("unequipped", known, r.skill, 0, true, true, true)
          if install then run("no_part_item", known, r.skill, 0, false, true, true) end
          run("none", unknown, 0, 99, true, false, false)
        end
      end
    end
  end
  VL.remove(veh)
end
