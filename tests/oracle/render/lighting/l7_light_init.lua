-- L7: the initial state of every light switch in the loaded area of a fresh world (spec/render/lighting-switches.md).
-- One row per light switch object: place, sprite, whether it lights its room (room light) or is a lamp of its own, whether it is on, whether it can be switched, the room's name and the room's switches.
-- Run: python3 tools/oracle/sim.py --script tests/oracle/render/lighting/l7_light_init.lua --id l7_NAME --bot --fast-stop --port 27XXX [--server-arg=-seed=NAME]
local ctx = ...
ctx.tick(200)
local p = ctx.player()
local TX, TY = 10697.5, 9383.5            -- the doorway house region; the scan is centred here when the move works
local before = { math.floor(p:getX()), math.floor(p:getY()) }
pcall(function() p:setX(TX) p:setY(TY) p:setZ(0) p:setLastX(TX) p:setLastY(TY) p:setLastZ(0) end)
ctx.tick(300)
local px, py = math.floor(p:getX()), math.floor(p:getY())
local landed = getCell():getGridSquare(10697, 9383, 0) ~= nil
ctx.emit({ tag = "move", before_x = before[1], before_y = before[2], after_x = px, after_y = py, landed = landed and 1 or 0 })
if not landed then px, py = before[1], before[2] end
local cell = getCell()
local gt = getGameTime()
local so = getSandboxOptions()
local function s(f) local ok, v = pcall(f) if ok then return v end return nil end
ctx.emit({ tag = "env", px = px, py = py, tod = gt:getTimeOfDay(), hydro = getWorld():isHydroPowerOn(), elec_mod = s(function() return so:getElecShutModifier() end),
	age_h = s(function() return gt:getWorldAgeHours() end), month = gt:getMonth(), day = gt:getDay() })
local seenRoom, seenBuilding = {}, {}
local n = 0
local R = 60
for x = px - R, px + R do
	for y = py - R, py + R do
		local sq = cell:getGridSquare(x, y, 0)
		if sq then
			local objs = sq:getObjects()
			for i = 0, objs:size() - 1 do
				local o = objs:get(i)
				if instanceof(o, "IsoLightSwitch") then
					local room = sq:getRoom()
					local row = { tag = "sw", x = x, y = y, z = 0, spr = s(function() return o:getSpriteName() end), on = s(function() return o:isActivated() and 1 or 0 end),
						can = s(function() return o:canSwitchLight() and 1 or 0 end), grid = s(function() return o:hasGridPower() and 1 or 0 end),
						elec = s(function() return sq:haveElectricity() and 1 or 0 end), bat = s(function() return o:getUseBattery() and 1 or 0 end),
						bulb = s(function() return o:hasLightBulb() and 1 or 0 end), pw = s(function() return o:getPower() end), out = sq:isOutside() and 1 or 0 }
					if room then
						row.room = s(function() return room:getName() end)
						row.rid = s(function() return sq:getRoomIDString() end)
						row.bld = s(function() return sq:getBuildingDef():getIDString() end)
						row.nsw = s(function() return room:getLightSwitches():size() end)
						row.res = s(function() return room:getRoomDef():getBuilding():isResidential() and 1 or 0 end)
					end
					ctx.emit(row)
					n = n + 1
				end
			end
		end
	end
end
ctx.emit({ tag = "done", n = n })
