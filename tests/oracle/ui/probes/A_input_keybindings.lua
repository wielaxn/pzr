-- context: menu
-- Rules I22, I28, I29: key code constants, the stock binding table, lookups, a probe binding with modifiers, isKeyDown by name.
local codes = {}
for _, n in ipairs({ "KEY_ESCAPE", "KEY_BACK", "KEY_TAB", "KEY_RETURN", "KEY_LCONTROL", "KEY_LSHIFT", "KEY_RSHIFT", "KEY_LMENU", "KEY_CAPITAL", "KEY_F1", "KEY_F10", "KEY_F11", "KEY_F12",
	"KEY_NUMPADENTER", "KEY_RCONTROL", "KEY_RMENU", "KEY_HOME", "KEY_UP", "KEY_LEFT", "KEY_RIGHT", "KEY_END", "KEY_DOWN", "KEY_DELETE", "KEY_A", "KEY_X", "KEY_C", "KEY_V", "KEY_W", "KEY_J" }) do
	codes[#codes + 1] = n .. "=" .. tostring(Keyboard[n])
end
P.emit("keyboard_constants", codes)
local rows = {}
for i = 1, #keyBinding do
	local b = keyBinding[i]
	if b.key ~= nil or b.value ~= nil then
		local name = b.value
		if name ~= nil and string.sub(name, 1, 1) ~= "[" then
			rows[#rows + 1] = name .. "=" .. tostring(getCore():getKey(name)) .. "/" .. tostring(getCore():getAltKey(name))
		end
	end
end
P.emit("stock_bindings_key_alt", rows)
P.emit("lookups", { unknownKey = getCore():getKey("NoSuchBindingName"), unknownAlt = getCore():getAltKey("NoSuchBindingName"),
	forwardIsW = getCore():isKey("Forward", Keyboard.KEY_W), forwardIsQ = getCore():isKey("Forward", Keyboard.KEY_Q), keyName = getKeyName(Keyboard.KEY_W), mouseName = getKeyName(10000) })
-- probe bindings: replaced on re-add, modifiers
getCore():addKeyBinding("ProbeBindPlain", Keyboard.KEY_J, 0, false, false, false)
getCore():addKeyBinding("ProbeBindShift", Keyboard.KEY_J, 0, true, false, false)
getCore():addKeyBinding("ProbeBindOther", Keyboard.KEY_K, 0, false, false, false)
getCore():addKeyBinding("ProbeBindOther", Keyboard.KEY_M, Keyboard.KEY_N, false, false, false)   -- replaces
P.emit("replace", { k = getCore():getKey("ProbeBindOther"), alt = getCore():getAltKey("ProbeBindOther") })
local function frames(n) for i = 1, n do P.wait(1) end end
frames(2)
P.keydown("j"); frames(2)
P.emit("j_only", { plain = isKeyDown("ProbeBindPlain"), shift = isKeyDown("ProbeBindShift"), rawJ = isKeyDown(Keyboard.KEY_J) })
P.keydown("shift"); frames(2)
P.emit("j_with_shift", { plain = isKeyDown("ProbeBindPlain"), shift = isKeyDown("ProbeBindShift"), shiftKeyDown = isShiftKeyDown() })
P.keyup("shift"); P.keyup("j"); frames(2)
P.keydown("n"); frames(2)
P.emit("alt_code_of_replaced_binding", { down = isKeyDown("ProbeBindOther") })
P.keyup("n"); frames(2)
