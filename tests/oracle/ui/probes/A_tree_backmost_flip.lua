-- context: menu
-- Rule T17(3): the order of two back-most elements, sampled every frame (the first run suggests it alternates).
local function idx(e) local ui = UIManager.getUI(); for i = 0, ui:size() - 1 do if ui:get(i) == e.javaObject then return i end end return -1 end
local function mk(x) local p = ISPanel:new(x, 100, 60, 60); p:initialise(); p:instantiate(); return p end
local a, b, c = mk(100), mk(200), mk(300)
a:addToUIManager(); b:addToUIManager(); c:addToUIManager()
P.wait(3)
a:backMost(); b:backMost()
local rows = {}
for i = 1, 12 do P.wait(1); rows[#rows + 1] = "a<b=" .. tostring(idx(a) < idx(b)) .. " c_front=" .. tostring(idx(c) > idx(a) and idx(c) > idx(b)) end
P.emit("two_backmost_per_frame", rows)
c:backMost()
rows = {}
for i = 1, 12 do P.wait(1); rows[#rows + 1] = idx(a) .. "," .. idx(b) .. "," .. idx(c) end
P.emit("three_backmost_indexes_per_frame", rows)
a:removeFromUIManager(); b:removeFromUIManager(); c:removeFromUIManager()
P.wait(2)
