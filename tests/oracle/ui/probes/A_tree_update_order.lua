-- context: menu
-- Rules T19, T20, T21: update order across a tree, the 10 Hz tick gate, the update callback of hidden elements.
local frame = 0
local seq, gaps, last = {}, {}, nil
local function mk(x, y, name)
	local p = ISPanel:new(x, y, 80, 60); p:initialise(); p:instantiate(); p.name = name
	p.update = function(self)
		if frame <= 40 then seq[#seq + 1] = frame .. ":" .. name end
		if name == "parent" then
			local now = getTimestampMs()
			if last then gaps[#gaps + 1] = now - last end
			last = now
		end
	end
	return p
end
local par = mk(100, 100, "parent"); local c1 = mk(0, 0, "child1"); local c2 = mk(0, 0, "child2")
local other = mk(300, 100, "other_root")
par:addChild(c1); par:addChild(c2)
c2.javaObject:setVisible(false)
par:addToUIManager(); other:addToUIManager()
local t0 = getTimestampMs()
for i = 1, 120 do P.wait(1); frame = frame + 1 end
local dt = getTimestampMs() - t0
P.emit("update_sequence_first_40_frames", seq)
local first = {}
for i = 1, math.min(#gaps, 20) do first[i] = gaps[i] end
P.emit("update_gaps_ms", first)
P.emit("totals", { frames = 120, elapsedMs = dt, parentUpdates = #gaps + 1, millisSinceLastUpdate = UIManager.getMillisSinceLastUpdate() })
par:removeFromUIManager(); other:removeFromUIManager()
P.wait(2)
