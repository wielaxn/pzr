-- mw1: the microwave: what switches it on and keeps it on.
local found = findContainers({microwave=true, stove=true})
local mw = found.microwave
if not mw then ctx.emit({kind="mw_none"}) else
  local steak = instanceItem("Base.Steak"); mw.cont:AddItem(steak)
  local function val(f) local ok, v = pcall(f); if ok then return v end return "ERR" end
  local function state(tag)
    ctx.emit({kind="mw1", tag=tag, act=val(function() return mw.obj:Activated() end), timer=val(function() return mw.obj:getTimer() end),
              powered=val(function() return mw.obj:checkObjectPowered() end), elec=val(function() return mw.obj:checkHaveElectricity() end), grid=val(function() return mw.obj:hasGridPower() end),
              heat=steak:getHeat(), cook=steak:getCookingTime(), cur=val(function() return mw.obj:getCurrentTemperature() end), max=val(function() return mw.obj:getMaxTemperature() end)})
  end
  state("start")
  pcall(function() mw.obj:setTimer(2) end); pcall(function() mw.obj:setActivated(true) end); state("timer2_on")
  for k = 1, 12 do ctx.tick(25); state("t" .. k * 25) end
  pcall(function() mw.obj:setTimer(30) end); pcall(function() mw.obj:Toggle() end); state("toggle_timer30")
  for k = 1, 8 do ctx.tick(50); state("u" .. k * 50) end
  if found.stove then
    local st = found.stove
    state("stove_check")
    pcall(function() st.obj:setActivated(true) end)
    ctx.tick(60)
    ctx.emit({kind="stove_ref", act=val(function() return st.obj:Activated() end), powered=val(function() return st.obj:checkObjectPowered() end), grid=val(function() return st.obj:hasGridPower() end), cur=val(function() return st.obj:getCurrentTemperature() end)})
    pcall(function() st.obj:setActivated(false) end)
  end
  mw.cont:Remove(steak)
end
ctx.emit({kind="mw1_done"})
