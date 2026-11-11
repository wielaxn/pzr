-- context: menu
-- Audio trace scenario `ui_menu_click` (tools/audio/trace_stock.py): the main menu idle, a hover over two buttons and off them, a click on OPTIONS,
-- a tab of the options screen, BACK, and ESC at the main menu. Every step writes a `mark` line (the wall-clock ms in the line is what the trace is
-- cut by); the harness lines the marks up with the FMOD calls of the shim. Coordinates are window pixels at 1280x720; the game's pointer row is the
-- host row minus one (measured, run s4), so every move adds one row.
local IDLE_MS = 8000
local SETTLE_MS = 1500
local BUTTON_X = 160
local FIRST_BUTTON_Y, SECOND_BUTTON_Y, OPTIONS_Y = 381, 423, 523
local EMPTY_X, EMPTY_Y = 700, 300
local AUDIO_TAB_X, TAB_Y = 574, 115
local BACK_X, BACK_Y = 562, 633

local function mark(name) P.emit("mark", { name = name }) end
local function move(x, y) P.mouse(x, y + 1) end
local function step(name, action, wait)
	mark(name .. "_start")
	action()
	P.waitMs(wait or SETTLE_MS)
	mark(name .. "_end")
end

step("idle", function() end, IDLE_MS)
step("pointer_in_empty", function() move(EMPTY_X, EMPTY_Y) end)
step("hover_first_button", function() move(BUTTON_X, FIRST_BUTTON_Y) end)
step("hover_second_button", function() move(BUTTON_X, SECOND_BUTTON_Y) end)
step("hover_off", function() move(EMPTY_X, EMPTY_Y) end)
step("hover_options", function() move(BUTTON_X, OPTIONS_Y) end)
step("click_options", function() P.click(1) end, 3000)
P.shot("options_open")
step("hover_audio_tab", function() move(AUDIO_TAB_X, TAB_Y) end)
step("click_audio_tab", function() P.click(1) end, 2000)
step("hover_back", function() move(BACK_X, BACK_Y) end)
step("click_back", function() P.click(1) end, 3000)
P.shot("options_closed")
step("esc_main_menu", function() P.key("esc") end, 3000)
mark("scenario_end")
