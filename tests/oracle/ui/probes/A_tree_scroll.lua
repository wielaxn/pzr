-- context: menu
-- Rules T5, T6, T7: absolute position truncation, scroll offsets of children, scrolls-with-parent off.
local par = ISPanel:new(100, 100, 300, 200); par:initialise(); par:instantiate()
local kid = ISPanel:new(10.7, 20.9, 50, 50); kid:initialise(); kid:instantiate()
local kid2 = ISPanel:new(5, 5, 20, 20); kid2:initialise(); kid2:instantiate()
local seen = {}
function par:onScrollPosChanged(xs, ys) seen[#seen + 1] = tostring(xs) .. "," .. tostring(ys) end
par:addChild(kid); kid:addChild(kid2)
par:addToUIManager()
P.wait(2)
local j = par.javaObject
P.emit("abs_plain", { kx = kid.javaObject:getAbsoluteX(), ky = kid.javaObject:getAbsoluteY(), k2x = kid2.javaObject:getAbsoluteX(), k2y = kid2.javaObject:getAbsoluteY() })
j:setScrollChildren(true)
j:setYScroll(-30.6); j:setXScroll(-4.2); j:setYScroll(-30.6)
P.wait(1)
P.emit("abs_scrolled", { kx = kid.javaObject:getAbsoluteX(), ky = kid.javaObject:getAbsoluteY(), k2x = kid2.javaObject:getAbsoluteX(), k2y = kid2.javaObject:getAbsoluteY(), xs = j:getXScroll(), ys = j:getYScroll() })
kid.javaObject:setScrollWithParent(false)
P.emit("abs_fixed_child", { kx = kid.javaObject:getAbsoluteX(), ky = kid.javaObject:getAbsoluteY(), k2x = kid2.javaObject:getAbsoluteX(), k2y = kid2.javaObject:getAbsoluteY() })
P.emit("scroll_callbacks", seen)
par:removeFromUIManager()
P.wait(2)
