-- context: menu
-- Rules W6, W7: pointer visibility flags, display-cursor switch, option values, manager texture slots.
local before = { visible = Mouse.isCursorVisible(), display = getCore():isDisplayCursor(), lockToWindow = getCore():getOptionLockCursorToWindow() }
P.emit("flags", before)
getCore():setDisplayCursor(false); P.wait(3)
P.emit("display_cursor_off", { visible = Mouse.isCursorVisible(), display = getCore():isDisplayCursor() })
getCore():setDisplayCursor(true); P.wait(3)
P.emit("display_cursor_on", { visible = Mouse.isCursorVisible() })
Mouse.setCursorVisible(false)
P.emit("set_visible_false_same_frame", { visible = Mouse.isCursorVisible() })
P.wait(2)
P.emit("after_frames", { visible = Mouse.isCursorVisible() })
P.emit("textures", { arrow = tostring(UIManager.getMouseArrow()), examine = tostring(UIManager.getMouseExamine()), attack = tostring(UIManager.getMouseAttack()), grab = tostring(UIManager.getMouseGrab()),
	last = tostring(UIManager.getLastMouseTexture()) })
local pan = ISPanel:new(100, 100, 100, 100); pan:initialise(); pan:instantiate(); pan:addToUIManager(); P.wait(2)
P.emit("force_cursor_off", { v = UIManager.isForceCursorVisible() })
pan.javaObject:setForceCursorVisible(true); P.wait(2)
P.emit("force_cursor_on_element_elsewhere", { v = UIManager.isForceCursorVisible() })
pan:removeFromUIManager(); P.wait(2)
