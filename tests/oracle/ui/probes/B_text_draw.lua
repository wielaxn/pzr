-- context: menu
-- Text placement on a flat background: left, centre, right, multi-line, scaled, with background, skip rules. Spec: drawing D25-D29, fonts F11 F12.
local panel = ISPanel:new(0, 0, getCore():getScreenWidth(), getCore():getScreenHeight())
panel.backgroundColor = {r = 0.15, g = 0.15, b = 0.35, a = 1}
panel.borderColor = {r = 0, g = 0, b = 0, a = 0}
function panel:render()
	local y = 10
	-- guide lines at x = 300
	self:drawRect(300, 0, 1, 400, 1, 1, 0, 0)
	self:drawText("Left text Small", 300, y, 1, 1, 1, 1, UIFont.Small)
	self:drawTextCentre("Centre text Small", 300, y + 30, 1, 1, 1, 1, UIFont.Small)
	self:drawTextRight("Right text Small", 300, y + 60, 1, 1, 1, 1, UIFont.Small)
	self:drawTextCentre("odd width W", 300, y + 90, 1, 1, 1, 1, UIFont.Small)
	self:drawTextCentre("line one\nline two longer\nshort", 300, y + 120, 1, 1, 1, 1, UIFont.Small)
	self:drawTextRight("line one\nline two longer\nshort", 300, y + 200, 1, 1, 1, 1, UIFont.Small)
	self:drawText("fraction x 10.7 y 10.9", 10.7, 300.9, 1, 1, 1, 1, UIFont.Small)
	self:drawText("negative frac -0.6", -0.6, 330, 1, 1, 1, 1, UIFont.Small)
	self:drawTextZoomed("zoom 1.5 Small", 10, 360, 1.5, 1, 1, 1, 1, UIFont.Small)
	self:drawTextZoomed("zoom 0.5 Small", 10, 390, 0.5, 1, 1, 1, 1, UIFont.Small)
	self:drawText("alpha 0.5", 400, 10, 1, 1, 1, 0.5, UIFont.Medium)
	self:drawText("alpha 0.0", 400, 40, 1, 1, 1, 0.0, UIFont.Medium)
	self:drawText("colour 1 0.5 0.25", 400, 70, 1, 0.5, 0.25, 1, UIFont.Medium)
	self.javaObject:drawTextWithBackground(UIFont.Small, "with background", 420, 130, 1, 1, 1, 1, 6, 4, 0, 0, 0, 0.8)
	self:drawText("top skip: y=-90", 600, -90, 1, 1, 1, 1, UIFont.Small)
	self:drawText("top skip: y=-110", 600, -110, 1, 1, 1, 1, UIFont.Small)
	self:drawText("Dialogue font", 400, 200, 1, 1, 1, 1, UIFont.Dialogue)
	self:drawText("Code font 0123", 400, 230, 1, 1, 1, 1, UIFont.Code)
	self:drawText("Handwritten", 400, 260, 1, 1, 1, 1, UIFont.Handwritten)
	self:drawText("Massive", 400, 300, 1, 1, 1, 1, UIFont.Massive)
	self:drawText("Large Medium", 400, 360, 1, 1, 1, 1, UIFont.Large)
end
panel:initialise() panel:instantiate() panel:addToUIManager()
P.wait(5)
P.shot("text_draw")
panel:removeFromUIManager()
