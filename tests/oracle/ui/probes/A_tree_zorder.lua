-- context: menu
-- Rules T17, T18: root list reorder passes (raise, always on top, back-most) and child bringToTop timing.
local function idx(e)
	local ui = UIManager.getUI()
	for i = 0, ui:size() - 1 do if ui:get(i) == e.javaObject then return i end end
	return -1
end
local function mk(x, y) local p = ISPanel:new(x, y, 80, 60); p:initialise(); p:instantiate(); return p end
local names = { "A", "B", "C", "D", "E", "F" }
local el = {}
for i, n in ipairs(names) do el[n] = mk(50 + i * 90, 100); el[n]:addToUIManager() end
P.wait(3)
local function order(tag)
	local list = {}
	for _, n in ipairs(names) do list[#list + 1] = n .. "=" .. tostring(idx(el[n]) - idx(el.A)) end
	P.emit(tag, list)
end
order("initial")
el.A:bringToTop()
order("raise_A_same_frame"); P.wait(1); order("raise_A_next_frame"); P.wait(1); order("raise_A_two_frames")
el.B:setAlwaysOnTop(true); P.wait(2); order("B_always_on_top")
el.A:bringToTop(); P.wait(2); order("raise_A_with_B_on_top")
el.F:backMost(); el.E:backMost(); P.wait(2); order("backmost_F_then_E")
el.C:bringToTop(); el.D:bringToTop(); P.wait(2); order("raise_C_then_D")
-- children
local par = mk(100, 300); par:addToUIManager()
local k1, k2, k3 = mk(0, 0), mk(0, 0), mk(0, 0)
par:addChild(k1); par:addChild(k2); par:addChild(k3)
P.wait(2)
local function corder(tag)
	local ctl = par.javaObject:getControls(); local o = {}
	for i = 0, ctl:size() - 1 do o[#o + 1] = (ctl:get(i) == k1.javaObject and "k1") or (ctl:get(i) == k2.javaObject and "k2") or "k3" end
	P.emit(tag, o)
end
corder("children_initial")
k1:bringToTop(); corder("child_raise_same_frame"); P.wait(1); corder("child_raise_next_frame")
k3:bringToTop(); k2:bringToTop(); P.wait(2); corder("child_raise_k3_then_k2")
par.javaObject:BringToTop(k3.javaObject); corder("parent_BringToTop_k3_immediate")
par.javaObject:setEnabled(false); k1:bringToTop(); P.wait(2); corder("parent_disabled_raise_k1")
par.javaObject:setEnabled(true); P.wait(2); corder("parent_enabled_again")
for _, n in ipairs(names) do el[n]:removeFromUIManager() end
par:removeFromUIManager()
P.wait(2)
