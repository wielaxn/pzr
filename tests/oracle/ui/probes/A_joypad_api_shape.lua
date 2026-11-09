-- context: menu
-- Rules J1, J4, J15: shape of the controller API with no controller attached; enum class sizes; index -1 and empty slots.
local d = {}
d.controllerCount = getControllerCount()
local conn = {}
for i = 0, 16 do conn[#conn + 1] = tostring(isControllerConnected(i)) end
d.connected_0_to_16 = conn
d.guid0 = getControllerGUID(0); d.name0 = getControllerName(0); d.buttonCount0 = getButtonCount(0)
d.joypadConnected = { tostring(isJoypadConnected(0)), tostring(isJoypadConnected(15)), tostring(isJoypadConnected(16)), tostring(isJoypadConnected(-1)) }
P.emit("slots", d)
local names, an1, an2 = {}, {}, {}
for _, v in ipairs(JoypadButton.getButtons()) do names[#names + 1] = tostring(v) end
for _, v in ipairs(JoypadAxis1d.getAxes()) do an1[#an1 + 1] = tostring(v) end
for _, v in ipairs(JoypadAxis2d.getAxes()) do an2[#an2 + 1] = tostring(v) end
P.emit("enums", { buttons = names, axes1d = an1, axes2d = an2, axisCount1d = JoypadAxis1d.getAxisCount() })
P.emit("values_no_controller", { down0 = isJoypadDown(0), up0 = isJoypadUp(0), rt0 = isJoypadRTPressed(0), rtAny = isJoypadRTPressed(-1), l3Any = isJoypadLeftStickButtonPressed(-1),
	moveX = getJoypadMovementAxisX(0), moveY = getJoypadMovementAxisY(0), aimX = getJoypadAimingAxisX(0), pov = getControllerPovX(0), axis = getControllerAxisValue(0, 0),
	dead = getControllerDeadZone(0, 0), buttonIsDown = JoypadButton.isButtonDown(0, 0), modeMouse = wasMouseActiveMoreRecentlyThanJoypad() })
P.emit("options", { style = getCore():getOptionControllerButtonStyle() })
