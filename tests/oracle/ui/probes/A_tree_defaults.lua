-- context: menu
-- Rules T1, T4, T27, T33 (spec/ui/element-tree.md): defaults of a fresh engine element, float storage, truncation, names.
local t = {}
local e = UIElement.new(t)
local d = {
	x = e:getX(), y = e:getY(), w = e:getWidth(), h = e:getHeight(),
	visible = e:isVisible(), enabled = e:isEnabled(),
	aTop = e:isAnchorTop(), aLeft = e:isAnchorLeft(), aRight = e:isAnchorRight(), aBottom = e:isAnchorBottom(),
	maxDraw = e:getMaxDrawHeight(), scrollH = e:getScrollHeight(), xs = e:getXScroll(), ys = e:getYScroll(),
	consume = e:isConsumeMouseEvents(), wantKeys = e:isWantKeyEvents(), wantExtra = e:isWantExtraMouseEvents(),
	ctx = e:getPlayerContext(), onlyPlayer = e:getRenderThisPlayerOnly(), follow = e:isFollowGameWorld(),
	defaultDraw = e:isDefaultDraw(), capture = e:isCapture(), scrollChildren = e:getScrollChildren(),
	scrollWithParent = e:getScrollWithParent(), onTop = e:isAlwaysOnTop(), back = e:isBackMost(),
	ignoreLoss = e:isIgnoreLossControl(), forceCursor = e:isForceCursorVisible(), reallyVisible = e:isReallyVisible(),
}
P.emit("defaults", d)
e:setX(0.1); e:setY(-0.7); e:setWidth(10.9); e:setHeight(3.3)
e:setMaxDrawHeight(12.9); e:setScrollHeight(-3.7)
P.emit("storage", { x = e:getX(), y = e:getY(), w = e:getWidth(), h = e:getHeight(), maxDraw = e:getMaxDrawHeight(), scrollH = e:getScrollHeight() })
e:clearMaxDrawHeight()
P.emit("cleared", { maxDraw = e:getMaxDrawHeight() })
local n0 = e:getUIName()
t.Type = "FooType"
local n1 = e:getUIName()
t.name = "bar"
local n2 = e:getUIName()
e:setUIName("explicit")
local n3 = e:getUIName()
P.emit("names", { noType = string.sub(n0, 1, 4), typeOnly = n1, typeName = n2, explicit = n3 })
e:setPlayerContext(3); e:setRenderThisPlayerOnly(2)
P.emit("player", { ctx = e:getPlayerContext(), only = e:getRenderThisPlayerOnly() })
