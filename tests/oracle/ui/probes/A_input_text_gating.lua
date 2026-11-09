-- context: menu
-- Rules I22 / I18: key queries below 10000 are false while a text box is in text-entry mode; a mouse code is unaffected.
local box = ISTextEntryBox:new("", 100, 100, 250, 26); box:initialise(); box:instantiate(); box:addToUIManager()
P.wait(3)
local K = Keyboard.KEY_J
P.keydown("j"); P.wait(3)
local before = { isKeyDown = isKeyDown(K), shift = isShiftKeyDown() }
P.keyup("j"); P.wait(2)
P.mouse(120, 111); P.wait(2); P.click(1); P.wait(2)
P.keydown("j"); P.wait(3)
local during = { isKeyDown = isKeyDown(K), isKeyDownRaw = tostring(GameKeyboard.isKeyDownRaw and GameKeyboard.isKeyDownRaw(K)), focused = box.javaObject:isFocused() }
P.keyup("j"); P.wait(2)
P.emit("key_down_with_and_without_entry", { without = before, with = during, text = box.javaObject:getText() })
box.javaObject:unfocus(); box:removeFromUIManager()
P.wait(2)
