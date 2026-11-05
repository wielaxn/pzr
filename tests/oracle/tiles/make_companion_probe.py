#!/usr/bin/env python3
"""Experiment E53: writes the explore probe that asks the stock server's companion-file managers (seating, seams, sprite
models, tile geometry, depth texture assignments) for every tile of the stock files, after initialising the managers the
server does not initialise by itself. Output file: .local/scratch/companion_probe.lua (keys from the files, values
from the game). Check with tests/oracle/tiles/check_companion.py. Our own code, stdlib only."""
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "tools" / "oracle"))
import pzmap
import pztilecompanion as pc

MEDIA = pzmap.install_media()


def keys(d):
    return "{" + ",".join('{"%s",%d,%d}' % (ts, c, r) for (ts, c, r) in d) + "}"


def main():
    seating = pc.read_seating(MEDIA / "seating.txt")
    seams = pc.read_seams(MEDIA / "seams.txt")
    models = pc.read_sprite_models(MEDIA / "spriteModels.txt")
    geometry = pc.read_geometry(MEDIA / "tileGeometry.txt")
    depth = pc.read_depth_assignments(MEDIA / "tileDepthTextureAssignments.txt")
    lua = ["local emit = ...",
           "local buf = {}",
           "local function put(s) buf[#buf + 1] = s if #buf >= 400 then emit(table.concat(buf, '\\n')) buf = {} end end",
           "local function f(v) return string.format('%.6f', v) end",
           "local function safe(tag, fn) local ok, e = pcall(fn) if not ok then put('ERR|' .. tag .. '|' .. tostring(e)) end end",
           "local function names(l) if l == nil then return '-' end local t = {} for i = 0, l:size() - 1 do t[#t + 1] = l:get(i) end return table.concat(t, ',') end",
           "local SEAT = " + keys(seating), "local SEAM = " + keys(seams), "local MODEL = " + keys(models),
           "local GEOM = " + keys(geometry),
           "local DEPTH = {" + ",".join('"%s"' % k for k in depth) + "}",
           # the seating manager is initialised by the server itself; the others are initialised here
           "SeamManager.getInstance():init() SpriteModelManager.getInstance():init() TileGeometryManager.getInstance():init()",
           "TileDepthTextureAssignmentManager.getInstance():init()",
           "local sm = SeatingManager.getInstance()",
           "for _, k in ipairs(SEAT) do safe('SEAT ' .. k[1] .. k[2] .. k[3], function() local n = sm:getTilePositionCount(k[1], k[2], k[3]) local t = {}",
           "  for i = 0, n - 1 do local v = sm:getTilePositionTranslate('game', k[1], k[2], k[3], i) t[#t + 1] = sm:getTilePositionID('game', k[1], k[2], k[3], i) .. '@' .. f(v:x()) .. ',' .. f(v:y()) .. ',' .. f(v:z()) end",
           "  put('SEAT|' .. k[1] .. '|' .. k[2] .. '|' .. k[3] .. '|' .. n .. '|' .. table.concat(t, ';') .. '|' .. tostring(sm:getTileProperty(k[1], k[2], k[3], 'BlockLeft')) .. '|' .. tostring(sm:getTileProperty(k[1], k[2], k[3], 'BlockRight'))) end) end",
           "local sem = SeamManager.getInstance()",
           "for _, k in ipairs(SEAM) do safe('SEAM', function() put('SEAM|' .. k[1] .. '|' .. k[2] .. '|' .. k[3] .. '|E=' .. names(sem:getTileJoinE('game', k[1], k[2], k[3], false)) .. '|S=' .. names(sem:getTileJoinS('game', k[1], k[2], k[3], false)) .. '|BE=' .. names(sem:getTileJoinBelowE('game', k[1], k[2], k[3], false)) .. '|BS=' .. names(sem:getTileJoinBelowS('game', k[1], k[2], k[3], false)) .. '|master=' .. tostring(sem:getTileProperty('game', k[1], k[2], k[3], 'master'))) end) end",
           "local spm = SpriteModelManager.getInstance()",
           "for _, k in ipairs(MODEL) do safe('MODEL', function() local m = spm:getTileProperties('game', k[1], k[2], k[3])",
           "  if m == nil then put('MODEL|' .. k[1] .. '|' .. k[2] .. '|' .. k[3] .. '|nil') else local tr, ro = m:getTranslate(), m:getRotate()",
           "    put('MODEL|' .. k[1] .. '|' .. k[2] .. '|' .. k[3] .. '|' .. tostring(m:getModelScriptName()) .. '|' .. tostring(m:getTextureName()) .. '|' .. f(tr:x()) .. ',' .. f(tr:y()) .. ',' .. f(tr:z()) .. '|' .. f(ro:x()) .. ',' .. f(ro:y()) .. ',' .. f(ro:z()) .. '|' .. f(m:getScale()) .. '|' .. tostring(m:getAnimationName()) .. '|' .. f(m:getAnimationTime()) .. '|' .. tostring(m:getRuntimeString())) end end) end",
           "local gm = TileGeometryManager.getInstance()",
           "local GKEYS = {'Surface','ItemHeight','Translucent','OpaquePixelsOnly','UseObjectDepthTexture','CurtainOffset'}",
           "for _, k in ipairs(GEOM) do safe('GEOM', function() local g = gm:getGeometry('game', k[1], k[2], k[3]) local t = {}",
           "  for _, key in ipairs(GKEYS) do t[#t + 1] = key .. '=' .. tostring(gm:getTileProperty('game', k[1], k[2], k[3], key)) end",
           "  put('GEOM|' .. k[1] .. '|' .. k[2] .. '|' .. k[3] .. '|' .. (g and g:size() or -1) .. '|' .. table.concat(t, '|')) end) end",
           "local dm = TileDepthTextureAssignmentManager.getInstance()",
           "for _, name in ipairs(DEPTH) do put('DEPTH|' .. name .. '|' .. tostring(dm:getAssignedTileName('game', name))) end",
           "put('DEPTH|zz_not_a_tile_0|' .. tostring(dm:getAssignedTileName('game', 'zz_not_a_tile_0')))",
           "emit(table.concat(buf, '\\n'))"]
    out = ROOT / ".local" / "scratch" / "companion_probe.lua"
    out.write_text("\n".join(lua) + "\n")
    print(f"wrote {out} ({out.stat().st_size} bytes)")


if __name__ == "__main__":
    main()
