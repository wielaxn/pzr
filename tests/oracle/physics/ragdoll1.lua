-- Physics 3: when is a body a simulated ragdoll? A zombie killed or knocked down at rest, and eight at once, with the ragdoll flags read at every update.
local P = Pz.lib("plib.lua")
P.quiet()
Pz.rec("ragdoll1")
local p = Pz.player()
local R = P.ROAD

local function flags(z)
    return { x = z:getX(), y = z:getY(), z = z:getZ(), h = Pz.call(z, "getHealth"), dead = Pz.call(z, "isDead"), floor = Pz.call(z, "isOnFloor"), rag = Pz.call(z, "isRagdoll"),
        sim = Pz.call(z, "isRagdollSimulationActive"), full = Pz.call(z, "isFullyRagdolling"), st = Pz.call(z, "getCurrentStateName"), kd = Pz.call(z, "isKnockedDown") }
end

local function watch(tag, zs, n)
    for i = 1, n do
        local rag, sim, full, dead, floor = 0, 0, 0, 0, 0
        local first = nil
        for k, z in ipairs(zs) do
            local f = flags(z)
            if f.rag then rag = rag + 1 end
            if f.sim then sim = sim + 1 end
            if f.full then full = full + 1 end
            if f.dead then dead = dead + 1 end
            if f.floor then floor = floor + 1 end
            if k == 1 then first = f end
        end
        Pz.log({ ev = "rw", tag = tag, i = i, rag = rag, sim = sim, full = full, dead = dead, floor = floor, x = first.x, y = first.y, zz = first.z, h = first.h, st = first.st })
        Pz.wait(1)
    end
end

local function place(k)
    Pz.tpHold(R.x0 + 30, R.y - 4, 0, 20, 14)
    Pz.clearZombies()
    local zs = {}
    for j = 1, k do
        local z = Pz.addZombie(R.x0 + 30 + 1.5 * (j % 4), R.y + 1.5 * math.floor(j / 4), 0, "Generic01", false)
        zs[#zs + 1] = z
    end
    Pz.track(zs)
    Pz.wait(5)
    return zs
end

local tests = {}
local function add(label, fn) tests[#tests + 1] = { label, fn } end
add("kill one", function()
    local zs = place(1)
    watch("kill_pre", zs, 30)
    Pz.call(zs[1], "Kill", p)
    watch("kill_one", zs, 900)
end)
add("sethealth zero", function()
    local zs = place(1)
    Pz.call(zs[1], "setHealth", 0)
    watch("health0", zs, 600)
end)
add("knock down", function()
    local zs = place(1)
    Pz.call(zs[1], "knockDown", true)
    watch("knock", zs, 600)
end)
add("kill eight", function()
    local zs = place(8)
    for _, z in ipairs(zs) do Pz.call(z, "Kill", p) end
    watch("kill_eight", zs, 900)
end)
add("kill thirty", function()
    local zs = place(30)
    for _, z in ipairs(zs) do Pz.call(z, "Kill", p) end
    watch("kill_thirty", zs, 900)
end)
P.sequence(tests)
Pz.done()
