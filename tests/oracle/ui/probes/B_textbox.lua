-- context: menu
-- Text entry box: frame, text, placeholder, cursor, selection, multi-line wrap, masked. Spec: fonts-and-text F26-F28, drawing D35.
local panel = ISPanel:new(0, 0, getCore():getScreenWidth(), getCore():getScreenHeight())
panel.backgroundColor = {r = 0.1, g = 0.1, b = 0.1, a = 1}
panel.borderColor = {r = 0, g = 0, b = 0, a = 0}
panel:initialise() panel:instantiate() panel:addToUIManager()
local function box(x, y, w, h, text, multi)
	local b = ISTextEntryBox:new(text, x, y, w, h)
	b:initialise() b:instantiate()
	if multi then b:setMultipleLine(true) end
	panel:addChild(b)
	return b
end
local b1 = box(20, 20, 200, 24, "single line text", false)
local b2 = box(20, 60, 200, 24, "", false)
b2.javaObject:setPlaceholderText("placeholder")
local b3 = box(20, 100, 160, 80, "multi line text that is long enough to wrap around the box width and more", true)
local b4 = box(20, 200, 200, 24, "secret", false)
b4:setMasked(true)
local b5 = box(20, 240, 80, 24, "overflowing single line text", false)
P.wait(5)
P.emit("box_state", {t1 = b1:getText(), inset_h = b1:getHeight(), h3 = b3:getHeight(), editable = b1:isEditable() and true or false})
P.shot("textbox_unfocused")
b1:focus() b5:focus()
P.wait(2)
b1.javaObject:setCursorPos(6)
P.wait(10)
P.shot("textbox_focused_blink_a")
P.wait(7)
P.shot("textbox_focused_blink_b")
b1:selectAll()
P.wait(3)
P.shot("textbox_select_all")
panel:removeFromUIManager()
