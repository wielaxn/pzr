-- context: menu
-- Rules I23 to I27: text box focus by click, typing, suppression of key events during entry, Enter / Escape / Tab callbacks, selection, limits, filters, focus loss.
local function moveTo(x, y)   -- P.mouse is in window pixels (1280x720): no calibration
	P.mouse(x, y + 1); P.wait(2)   -- the game's pointer row is the host row minus one (measured, run s4)
end
local LOG = {}
local box = ISTextEntryBox:new("", 100, 100, 250, 26)
box:initialise(); box:instantiate()
box.onCommandEntered = function() LOG[#LOG + 1] = "onCommandEntered" end
box.onTextChange = function() LOG[#LOG + 1] = "onTextChange:" .. box.javaObject:getText() end
box.onOtherKey = function(self, k) LOG[#LOG + 1] = "onOtherKey(" .. tostring(k) .. ")" end
box.onLostFocus = function() LOG[#LOG + 1] = "onLostFocus" end
local other = ISTextEntryBox:new("", 100, 200, 250, 26)
other:initialise(); other:instantiate()
other.onLostFocus = function() LOG[#LOG + 1] = "other.onLostFocus" end
box:addToUIManager(); other:addToUIManager()
local ev = {}
local function ks(k) ev[#ev + 1] = "OnKeyStartPressed(" .. k .. ")" end
local function kp(k) ev[#ev + 1] = "OnKeyPressed(" .. k .. ")" end
Events.OnKeyStartPressed.Add(ks); Events.OnKeyPressed.Add(kp)
P.wait(3)
local function state(tag)
	P.emit(tag, { text = box.javaObject:getText(), focused = box.javaObject:isFocused(), otherFocused = other.javaObject:isFocused(), cursor = box.javaObject:getCursorPos(),
		log = LOG, keyEvents = ev })
	LOG = {}; ev = {}
end
state("initial")
moveTo(120, 110); P.click(1); P.wait(3); state("after_click_in_box")
P.key("a"); P.key("b"); P.key("c"); P.wait(2); state("typed_abc")
P.key("BackSpace"); P.wait(2); state("backspace")
P.key("Left"); P.key("Left"); P.key("x"); P.wait(2); state("insert_in_middle")
P.keydown("Control_L"); P.key("a"); P.keyup("Control_L"); P.key("z"); P.wait(2); state("select_all_then_type_replaces")
P.key("Return"); P.wait(2); state("return")
P.key("Tab"); P.wait(2); state("tab")
P.key("Escape"); P.wait(2); state("escape")
box.javaObject:setMaxTextLength(3); box.javaObject:SetText("")
P.key("1"); P.key("2"); P.key("3"); P.key("4"); P.wait(3); state("max_length_3_typed_1234")
box.javaObject:setMaxTextLength(-1); box.javaObject:SetText(""); box.javaObject:setOnlyNumbers(true)
P.key("1"); P.key("a"); P.key("minus"); P.key("period"); P.key("2"); P.wait(3); state("only_numbers_typed_1a-.2")
box.javaObject:setOnlyNumbers(false); box.javaObject:SetText(""); box.javaObject:setOnlyText(true)
P.key("1"); P.key("a"); P.key("B"); P.wait(3); state("only_text_typed_1aB")
box.javaObject:setOnlyText(false); box.javaObject:SetText(""); box.javaObject:setForceUpperCase(true)
P.key("q"); P.wait(3); state("force_upper_case")
box.javaObject:setForceUpperCase(false)
moveTo(120, 210); P.click(1); P.wait(3); state("click_in_other_box")
moveTo(600, 400); P.click(1); P.wait(3); state("click_nowhere")
Events.OnKeyStartPressed.Remove(ks); Events.OnKeyPressed.Remove(kp)
box:removeFromUIManager(); other:removeFromUIManager()
P.wait(2)
