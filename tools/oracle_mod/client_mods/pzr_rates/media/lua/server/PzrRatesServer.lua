-- pzr_rates, server half: places zombies around a player on request, and removes them (tools/oracle/client_rates.py).
-- Client command module "pzr_rates": "spawn" { n, ring } puts n zombies on a ring of `ring` tiles around the sender,
-- "clear" removes every zombie of the cell (spawn clears first). Reply (server command): "spawned" { asked, ok } / "cleared" { removed }.
if isClient() then return end

local MODULE = "pzr_rates"
local DEFAULT_RING = 12

local function say(msg) print("[pzr_rates:server] " .. msg) end

local function spawn(player, args)
    pcall(function() player:setGodMod(true) end)
    local want, ring = tonumber(args.n) or 0, tonumber(args.ring) or DEFAULT_RING
    local px, py, pz = math.floor(player:getX()), math.floor(player:getY()), math.floor(player:getZ())
    local ok = 0
    for k = 1, want do
        local ang = (k / want) * 2 * math.pi
        if pcall(addZombiesInOutfit, px + math.floor(ring * math.cos(ang)), py + math.floor(ring * math.sin(ang)), pz,
            1, "Generic01", 0, false, false, false, false, false, false, 1.0) then ok = ok + 1 end
    end
    say("spawn asked " .. want .. " ok " .. ok)
    sendServerCommand(player, MODULE, "spawned", { asked = want, ok = ok })
end

local function clear(player)
    local list = getCell():getZombieList()
    local removed = 0
    for i = list:size() - 1, 0, -1 do
        local z = list:get(i)
        if pcall(function() z:removeFromWorld() z:removeFromSquare() end) then removed = removed + 1 end
    end
    say("cleared " .. removed)
    sendServerCommand(player, MODULE, "cleared", { removed = removed })
end

Events.OnClientCommand.Add(function(module, command, player, args)
    if module ~= MODULE then return end
    if command == "spawn" then spawn(player, args or {}) elseif command == "clear" then clear(player) end
end)
