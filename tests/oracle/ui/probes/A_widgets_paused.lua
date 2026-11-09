-- context: world
-- Rule W3: the game-paused label (needs a world). Screenshots for the picture comparison; state values emitted.
P.wait(30)
local sc = UIManager.getSpeedControls()
sc:SetCurrentGameSpeed(0)
P.wait(10)
P.emit("paused", { isGamePaused = isGamePaused(), shown = UIManager.isShowPausedMessage(), screenW = getCore():getScreenWidth(), screenH = getCore():getScreenHeight(),
	fontHeight = getTextManager():getFontHeight(UIFont.Small), fontHeightMedium = getTextManager():getFontHeight(UIFont.Medium), fontHeightLarge = getTextManager():getFontHeight(UIFont.Large), textWidth = getTextManager():MeasureStringX(UIFont.Small, getText("IGUI_GamePaused")) })
P.shot("paused_label_on")
setShowPausedMessage(false); P.wait(4)
P.emit("label_switch_off", { shown = UIManager.isShowPausedMessage() })
P.shot("paused_label_off")
setShowPausedMessage(true)
UIManager.setVisibleAllUI(false); P.wait(4)
P.shot("paused_all_ui_hidden")
UIManager.setVisibleAllUI(true)
sc:SetCurrentGameSpeed(1)
P.wait(10)
