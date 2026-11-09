-- context: world
-- Rule W9: HUD placement from the screen size: clock, speed controls, moodle panel 0, debug console.
P.wait(40)
local clk, sc, mo, dbg = UIManager.getClock(), UIManager.getSpeedControls(), UIManager.getMoodleUI(0), UIManager.getDebugConsole()
local function box(e) if e == nil then return "nil" end return e:getX() .. "," .. e:getY() .. "," .. e:getWidth() .. "," .. e:getHeight() .. ",vis=" .. tostring(e:isVisible()) end
P.emit("hud", { screenW = getCore():getScreenWidth(), screenH = getCore():getScreenHeight(), clockSizeOption = getCore():getOptionClockSize(), players = getNumActivePlayers(),
	clock = box(clk), speed = box(sc), moodle0 = box(mo), debugConsole = box(dbg) })
UIManager.setVisibleAllUI(false); P.wait(3)
UIManager.resize()
P.emit("hud_all_ui_hidden", { clock = box(clk), speed = box(sc), moodle0 = box(mo) })
UIManager.setVisibleAllUI(true); UIManager.resize(); P.wait(3)
