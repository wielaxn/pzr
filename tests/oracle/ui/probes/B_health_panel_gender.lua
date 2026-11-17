-- context: world
-- Whether the engine's health panel (NewHealthPanel) is wider for a female character: the width and height of a panel made for the player as it is, then as the other sex.
P.wait(30)
local pl = getPlayer()
local desc = pl:getDescriptor()
local function made(tag)
	local panel = ISNewHealthPanel:new(11, 11, pl)
	panel:initialise(); panel:instantiate()
	local jo = panel.javaObject
	P.emit(tag, { female = tostring(desc:isFemale()), w = jo:getWidth(), h = jo:getHeight() })
end
made("as_is")
desc:setFemale(not desc:isFemale())
made("flipped")
desc:setFemale(not desc:isFemale())
made("back")
P.done()
