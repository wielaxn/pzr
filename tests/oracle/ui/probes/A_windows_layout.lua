-- context: menu
-- Rule W8: the window layout file (layout.ini): existence, block headers and window names only (geometry is not emitted).
local reader = getFileReader("layout.ini", false)
if reader == nil then
	P.emit("layout_ini", { exists = false })
else
	local blocks, names, n = {}, {}, 0
	while true do
		local line = reader:readLine()
		if line == nil then break end
		n = n + 1
		if string.sub(line, 1, 1) == "[" then blocks[#blocks + 1] = line
		elseif line ~= "" then names[#names + 1] = (string.match(line, "^(%S+)")) end
	end
	reader:close()
	P.emit("layout_ini", { exists = true, lines = n, blocks = blocks, windows = names })
end
P.emit("registered", { windowsKnownToManager = (ISLayoutManager ~= nil) and (ISLayoutManager.layouts ~= nil) })
