-- context: menu
-- Rules T13, T15: deferred root list changes, AddUI on a listed element, child list edits, ClearChildren keeps parent links.
local function idx(e)
	local ui = UIManager.getUI()
	for i = 0, ui:size() - 1 do if ui:get(i) == e.javaObject then return i end end
	return -1
end
local function mk(x, y) local p = ISPanel:new(x, y, 80, 60); p:initialise(); p:instantiate(); return p end
local a, b, c = mk(100, 100), mk(200, 100), mk(300, 100)
local n0 = UIManager.getUI():size()
UIManager.AddUI(a.javaObject)
local sameFrame = { size = UIManager.getUI():size() - n0, idxA = idx(a), reallyA = a.javaObject:isReallyVisible() }
P.wait(1)
local nextFrame = { size = UIManager.getUI():size() - n0, idxA = idx(a), reallyA = a.javaObject:isReallyVisible() }
UIManager.AddUI(b.javaObject); UIManager.AddUI(c.javaObject)
P.wait(1)
local order1 = { idx(a) - idx(a), idx(b) - idx(a), idx(c) - idx(a) }
UIManager.AddUI(a.javaObject)   -- already listed: removed and re-appended on top
P.wait(1)
local order2 = { idx(a) - idx(b), idx(c) - idx(b) }
UIManager.RemoveElement(b.javaObject)
local rmSame = { size = UIManager.getUI():size() - n0 }
P.wait(1)
local rmNext = { size = UIManager.getUI():size() - n0, idxB = idx(b) }
UIManager.RemoveElement(b.javaObject)   -- not listed: nothing happens
P.wait(1)
local rmTwice = { size = UIManager.getUI():size() - n0 }
UIManager.AddUI(b.javaObject); UIManager.RemoveElement(b.javaObject)   -- remove cancels the pending add
P.wait(1)
local addThenRemove = { idxB = idx(b), size = UIManager.getUI():size() - n0 }
P.emit("add_same_frame", sameFrame); P.emit("add_next_frame", nextFrame); P.emit("order_after_adds", order1)
P.emit("order_after_readd_a", order2); P.emit("remove_same_frame", rmSame); P.emit("remove_next_frame", rmNext)
P.emit("remove_twice", rmTwice); P.emit("add_then_remove", addThenRemove)
-- child list
local par = mk(100, 250); par:addChild(a); -- a is a root element too; the shipped Lua would detach it first
local k1, k2, k3 = mk(0, 0), mk(0, 0), mk(0, 0)
par:addChild(k1); par:addChild(k2); par:addChild(k3)
local ctl = par.javaObject:getControls()
local order = {}
for i = 0, ctl:size() - 1 do order[#order + 1] = (ctl:get(i) == k1.javaObject and "k1") or (ctl:get(i) == k2.javaObject and "k2") or (ctl:get(i) == k3.javaObject and "k3") or "other" end
P.emit("child_order", order)
par.javaObject:RemoveChild(k2.javaObject)
P.emit("after_remove_child", { size = ctl:size(), parentNil = (k2.javaObject:getParent() == nil) })
par.javaObject:ClearChildren()
P.emit("after_clear", { size = ctl:size(), k1ParentKept = (k1.javaObject:getParent() == par.javaObject) })
UIManager.RemoveElement(a.javaObject); UIManager.RemoveElement(c.javaObject)
P.wait(2)
