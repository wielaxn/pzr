-- context: menu
-- CN language: measure characters of the stock Chinese (Simplified) text that the CN font may lack, and some it has. Spec: translations L3, fonts F10 F17. Run with language CN.
local tm = getTextManager()
local function w(s) local ok, v = pcall(tm.MeasureStringX, tm, UIFont.Small, s) if ok then return v end return -1 end
local missing = {{20204, "\228\187\172"}, {36825, "\232\191\153"}, {26469, "\230\157\165"}, {26102, "\230\151\182"}, {20026, "\228\184\186"}, {24320, "\229\188\128"}, {23558, "\229\176\134"}, {29616, "\231\142\176"}, {36807, "\232\191\135"}, {27809, "\230\178\161"}, {23545, "\229\175\185"}, {21306, "\229\140\186"}, {35828, "\232\175\180"}, {21527, "\229\144\151"}, {35834, "\232\175\186"}, {20987, "\229\135\187"}, {20891, "\229\134\155"}, {29233, "\231\136\177"}, {36824, "\232\191\152"}, {24403, "\229\189\147"}, {25253, "\230\138\165"}, {20869, "\229\134\133"}, {35753, "\232\174\169"}, {24102, "\229\184\166"}}
local present = {{30340, "\231\154\132"}, {25105, "\230\136\145"}, {20320, "\228\189\160"}, {22312, "\229\156\168"}, {26159, "\230\152\175"}, {19968, "\228\184\128"}, {20102, "\228\186\134"}, {26377, "\230\156\137"}}
local rows = {}
for _, g in ipairs(missing) do rows[#rows + 1] = {g[1], w(g[2])} end
local rows2 = {}
for _, g in ipairs(present) do rows2[#rows2 + 1] = {g[1], w(g[2])} end
local cps, ws, cps2, ws2 = {}, {}, {}, {}
for i, r in ipairs(rows) do cps[i] = r[1] ws[i] = r[2] end
for i, r in ipairs(rows2) do cps2[i] = r[1] ws2[i] = r[2] end
P.emit("cn_missing_sample", {codes = cps, widths = ws, language = getCore():getOptionLanguageName(), smallHeight = tm:getFontHeight(UIFont.Small)})
P.emit("cn_present_sample", {codes = cps2, widths = ws2})
local panel = ISPanel:new(0, 0, getCore():getScreenWidth(), getCore():getScreenHeight())
panel.backgroundColor = {r = 0.2, g = 0.2, b = 0.2, a = 1}
panel.borderColor = {r = 0, g = 0, b = 0, a = 0}
function panel:render()
	local x = 20
	for i, g in ipairs(missing) do self:drawText("|" .. g[2] .. "|", 20 + ((i - 1) % 12) * 60, 20 + math.floor((i - 1) / 12) * 40, 1, 1, 1, 1, UIFont.Medium) end
	for i, g in ipairs(present) do self:drawText("|" .. g[2] .. "|", 20 + (i - 1) * 60, 140, 1, 1, 1, 1, UIFont.Medium) end
end
panel:initialise() panel:instantiate() panel:addToUIManager()
P.wait(5)
P.shot("cn_glyph_sample")
panel:removeFromUIManager()
