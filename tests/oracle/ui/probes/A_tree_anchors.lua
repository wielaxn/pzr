-- context: menu
-- Rules T8, T9: anchored children follow a parent size change at the next update, using the delta of the latest change only.
local par = ISPanel:new(100, 100, 300, 200); par:initialise(); par:instantiate()
local function child(x, y, w, h, t, b, l, r)
	local c = ISPanel:new(x, y, w, h); c:initialise(); c:instantiate()
	c.javaObject:setAnchorTop(t); c.javaObject:setAnchorBottom(b); c.javaObject:setAnchorLeft(l); c.javaObject:setAnchorRight(r)
	par:addChild(c)
	return c
end
local a = child(10, 10, 50, 50, true, false, true, false)   -- default anchors
local b = child(10, 100, 50, 50, false, true, false, true)  -- bottom + right: moves
local c = child(10, 10, 100, 50, true, true, true, true)    -- all: stretches
local inner = ISPanel:new(5, 5, 40, 20); inner:initialise(); inner:instantiate()
inner.javaObject:setAnchorRight(true); inner.javaObject:setAnchorBottom(true)
c:addChild(inner)
par:addToUIManager()
P.wait(3)
local function snap(tag)
	P.emit(tag, { ax = a:getX(), ay = a:getY(), aw = a:getWidth(), ah = a:getHeight(),
		bx = b:getX(), by = b:getY(), bw = b:getWidth(), bh = b:getHeight(),
		cx = c:getX(), cy = c:getY(), cw = c:getWidth(), ch = c:getHeight(),
		iw = inner:getWidth(), ih = inner:getHeight() })
end
snap("before")
par.javaObject:setWidth(340); par.javaObject:setHeight(230)
snap("same_frame_before_update")
P.wait(2)
snap("after_one_change")
par.javaObject:setWidth(400); par.javaObject:setWidth(450)   -- two changes before the next update
P.wait(2)
snap("after_two_changes")
par.javaObject:setWidthSilent(500)
P.wait(2)
snap("after_silent_change")
par:removeFromUIManager()
P.wait(2)
