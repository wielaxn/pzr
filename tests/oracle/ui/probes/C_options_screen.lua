-- context: menu
-- Spec: spec/ui/options.md O1, O3, O5; the options screen over the main menu (interface step U5). Opens the options screen with the OPTIONS button, takes a picture of
-- each of its seven tabs (window pixels at 1280 by 720) and, with the menu screen hidden, a picture of the background alone, changes a few controls and presses
-- ACCEPT, which writes `options.ini`; the run's `client_options.ini` is the file the screen wrote, and `keysB42.ini` is the key file it wrote (with --keep-scratch).
local function click(x, y)
	P.mouse(x, y + 1); P.wait(3)    -- the game's pointer row is the host row minus one (measured, run s4)
	P.click(1); P.wait(3)
end
local function pair(name)
	P.shot(name)
	MainScreen.instance:setVisible(false); P.wait(1)
	P.shot(name .. "_background")
	MainScreen.instance:setVisible(true); P.wait(2)
end
P.wait(180)
click(160, 523)                      -- OPTIONS
P.wait(40)
pair("options_tab1")
local tabs = { 461, 574, 671, 787, 903, 1015 }
for i, x in ipairs(tabs) do
	click(x, 115); P.wait(20)
	pair("options_tab" .. (i + 1))
end
click(461, 115); P.wait(20)          -- the interface tab
click(690, 368)                      -- Show Crafting XP
click(753, 443); P.wait(10)          -- the Inventory Font choice list
P.shot("combo_open")
click(753, 514); P.wait(5)           -- its third row
P.shot("combo_chosen")
click(574, 115); P.wait(20)          -- the audio tab
click(705, 140)                      -- the Sound Volume slider
P.wait(5)
P.shot("slider_set")
click(297, 115); P.wait(20)          -- back to the first tab
click(703, 244); click(703, 269)     -- Vertical Sync and Pause on Focus Loss
P.wait(10)
P.shot("options_changed")
local core = getCore()
P.emit("before_accept", { vsync = core:getOptionVSync(), pause = core:getOptionPauseOnFocusloss(), fullscreen = core:isFullScreen(), w = core:getScreenWidth(), h = core:getScreenHeight(),
	crafting = core:getOptionShowCraftingXP(), inventory = core:getOptionInventoryFont(), sound = core:getOptionSoundVolume() })
click(635, 633)                      -- ACCEPT
P.wait(60)
P.emit("after_accept", { vsync = core:getOptionVSync(), pause = core:getOptionPauseOnFocusloss(), crafting = core:getOptionShowCraftingXP(), inventory = core:getOptionInventoryFont(), sound = core:getOptionSoundVolume() })
P.shot("after_accept")
