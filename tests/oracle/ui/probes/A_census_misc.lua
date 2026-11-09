-- context: menu
-- Rules T39, W21: getISUIStackTrace, frame-rate numbers read by the UI.
local pf = getPerformance()
P.emit("stack_trace", { value = tostring(getISUIStackTrace(9)), debug = tostring(getCore():getDebug()) })
P.emit("framerates", { framerate = pf:getFramerate(), uncapped = tostring(pf:isFramerateUncapped()), uiRender = pf:getUIRenderFPS(), optionUiRender = getCore():getOptionUIRenderFPS(), offscreen = tostring(getCore():getOptionUIFBO()),
	lightingFps = pf:getLightingFPS(), systemUncapped = tostring(SystemDisabler and SystemDisabler.getUncappedFPS and SystemDisabler.getUncappedFPS() or "n/a") })
