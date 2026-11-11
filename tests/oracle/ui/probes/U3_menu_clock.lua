-- context: menu
-- The game clock's frame multipliers at the main menu and the alpha the menu draws its logo with, frame by frame (interface step U3):
-- the logo fades in at a speed that follows the clock's multiplier, so a wrong multiplier shows as a logo of the wrong grey.
local logo = nil
local drawn = ISUIElement.drawTextureScaled
ISUIElement.drawTextureScaled = function(self, texture, x, y, w, h, a, r, g, b, ...)
    if w and h and w > 300 and h > 200 then logo = { w = w, h = h, a = a, r = r, g = g, b = b } end
    return drawn(self, texture, x, y, w, h, a, r, g, b, ...)
end
local gt = getGameTime()
local frames = 0
local function report(tag)
    P.emit(tag, {
        frame = frames,
        multiplier = gt:getMultiplier(), trueMultiplier = gt:getTrueMultiplier(),
        inMenu = gt:getMultiplierInMenu(), thirty = gt:getThirtyFPSMultiplier(), thirtyInMenu = gt:getThirtyFPSMultiplierInMenu(),
        secondsSinceUpdate = gt:getRealworldSecondsSinceLastUpdate(),
        logo = logo,
    })
end
local marks = { [1] = true, [10] = true, [30] = true, [60] = true, [120] = true, [180] = true, [240] = true, [300] = true }
for i = 1, 300 do
    P.wait(1)
    frames = i
    if marks[i] then report("clock") end
end
P.shot("u3_menu_clock")
