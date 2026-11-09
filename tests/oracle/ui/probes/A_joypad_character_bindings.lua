-- context: menu
-- Rule J20: the 28 character joypad bindings with their defaults and the two axis bindings; works without a controller.
local rows = {}
for _, b in ipairs(CharacterJoypadButtonBinding.allBindings()) do
	local btn, a1, a2 = b:getJoypadButton(), b:getJoypadAxis1d(), b:getJoypadAxis2d()
	rows[#rows + 1] = tostring(b) .. "=" .. tostring(btn) .. "/" .. tostring(a1) .. "/" .. tostring(a2) .. "/" .. string.format("%.3f", b:getAxisMinThreshold()) .. "/" .. tostring(b:isAxisMaxThresholdInfinity())
end
P.emit("button_bindings", rows)
local ax = {}
for _, b in ipairs(CharacterJoypadAxis2dBinding.allBindings()) do ax[#ax + 1] = tostring(b) .. "=" .. tostring(b:getJoypadAxis()) end
P.emit("axis_bindings", ax)
local f = CharacterJoypadButtonBinding.findBindings(JoypadButton.B)
local names = {}
for _, b in ipairs(f) do names[#names + 1] = tostring(b) end
P.emit("find_B", names)
local r = CharacterJoypadButtonBinding.findBindings(JoypadAxis1d.RightTrigger)
local n2 = {}
for _, b in ipairs(r) do n2[#n2 + 1] = tostring(b) end
P.emit("find_right_trigger", n2)
-- edits (restored at the end)
local aim, wt = CharacterJoypadButtonBinding.fromString("Aim"), CharacterJoypadButtonBinding.fromString("WalkTo")
wt:addBinding(JoypadAxis1d.LeftTrigger)
P.emit("addBinding_axis", { min = wt:getAxisMinThreshold(), infinity = tostring(wt:isAxisMaxThresholdInfinity()), axis = tostring(wt:getJoypadAxis1d()) })
wt:moveBindingFrom(aim)
P.emit("moveBindingFrom", { wtAxis2d = tostring(wt:getJoypadAxis2d()), aimAxis2d = tostring(aim:getJoypadAxis2d()), aimMin = aim:getAxisMinThreshold() })
CharacterJoypadButtonBinding.setAllToDefault()
P.emit("after_setAllToDefault", { wtButton = tostring(wt:getJoypadButton()), wtAxis2d = tostring(wt:getJoypadAxis2d()), aimAxis2d = tostring(aim:getJoypadAxis2d()), nilName = tostring(CharacterJoypadButtonBinding.fromString("NoSuch")) })
P.emit("translation_key", { key = aim:getNameTranslationKey() })
