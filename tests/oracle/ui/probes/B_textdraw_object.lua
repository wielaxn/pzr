-- context: menu
-- Rich text object size and parse. Spec: fonts-and-text F22-F25.
local function try(f, ...)
	local ok, v = pcall(f, ...)
	if ok then return v end
	return "ERR"
end
local cases = {
	"plain text", "[col=255,0,0]red[/] plain", "[col=300,0,0]bad colour[/] x", "[fnt=Medium]medium[/] small", "[fnt=Bogus]x[/]", "[img=music] note",
	"[img=Axe] item", "[img=media/ui/ArrowUp.png] arrow", "line one[br/]line two", "[COL=1,2,3]upper tag[/]", "[col=1,2,3][col=4,5,6]nested[/][/]",
	"a very long word aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa", "two  spaces and\ttab", "[cdt=2]clock", "unclosed [col=0,255,0]green", "[col=0,255,0]",
}
for _, limit in ipairs({-1, 12}) do
	for i, s in ipairs(cases) do
		local o = TextDrawObject.new(255, 255, 255, true, true, true, true, true, false)
		o:setDefaultFont(UIFont.Small)
		if limit > 0 then o:setMaxCharsPerLine(limit) end
		o:ReadString(s)
		P.emit("tdo", {i = i, input = s, limit = limit, w = o:getWidth(), h = o:getHeight(), unformatted = o:getUnformatted(), original = o:getOriginal()})
	end
end
local panel = ISPanel:new(0, 0, getCore():getScreenWidth(), getCore():getScreenHeight())
panel.backgroundColor = {r = 0.3, g = 0.3, b = 0.3, a = 1}
panel.borderColor = {r = 0, g = 0, b = 0, a = 0}
local objs = {}
for i, s in ipairs({cases[2], cases[4], cases[6], cases[9], cases[12]}) do
	local o = TextDrawObject.new(255, 255, 255, true, true, true, true, true, false)
	o:setDefaultFont(UIFont.Small)
	o:setOutlineColors(0, 0, 0)
	o:ReadString(s)
	objs[i] = o
end
function panel:render()
	for i, o in ipairs(objs) do
		o:setHorizontalAlign("left")
		o:Draw(40, 20 + (i - 1) * 50, i % 2 == 0)
		self:drawRect(300, 20 + (i - 1) * 50, 1, 40, 1, 1, 0, 0)
		o:setHorizontalAlign("center")
		o:Draw(300, 20 + (i - 1) * 50, i % 2 == 0)
	end
end
panel:initialise() panel:instantiate() panel:addToUIManager()
P.wait(5)
P.shot("textdraw_object")
panel:removeFromUIManager()
