-- context: menu
-- Frame rate of the main menu without the census wrappers: frames per wall second over ten seconds, and the screen size the game reports.
local f0, t0 = P.frame(), P.ms()
P.waitMs(10000)
local f1, t1 = P.frame(), P.ms()
local core = getCore()
P.emit("fps_menu", { frames = f1 - f0, ms = t1 - t0, fps = (f1 - f0) * 1000 / (t1 - t0), screenW = core:getScreenWidth(), screenH = core:getScreenHeight() })
