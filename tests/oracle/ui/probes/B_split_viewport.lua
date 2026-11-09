-- context: world
-- Per-player rectangles and a floating-text element (follows the game world) drawn in the player's viewport. Spec: render-stage G3 G5.
local n = getNumActivePlayers()
local rects = {}
for p = 0, 3 do
	rects[#rects + 1] = getPlayerScreenLeft(p) .. "," .. getPlayerScreenTop(p) .. "," .. getPlayerScreenWidth(p) .. "," .. getPlayerScreenHeight(p)
end
P.emit("rects", {players = n, rects = rects, screenW = getCore():getScreenWidth(), screenH = getCore():getScreenHeight()})
local el = ISPanel:new(0, 0, 200, 60)
el.backgroundColor = {r = 0, g = 0.5, b = 0, a = 1}
el.borderColor = {r = 1, g = 1, b = 1, a = 1}
el:initialise() el:instantiate()
el:setFollowGameWorld(true)
function el:render() self:drawText("follow world 0,0", 5, 5, 1, 1, 1, 1, UIFont.Small) end
el:addToUIManager()
local root = ISPanel:new(0, 0, 200, 60)
root.backgroundColor = {r = 0.5, g = 0, b = 0, a = 1}
root.borderColor = {r = 1, g = 1, b = 1, a = 1}
root:initialise() root:instantiate()
function root:render() self:drawText("ordinary root", 5, 5, 1, 1, 1, 1, UIFont.Small) end
root:addToUIManager()
root:setY(100)
P.wait(10)
P.shot("split_viewport")
el:removeFromUIManager() root:removeFromUIManager()
