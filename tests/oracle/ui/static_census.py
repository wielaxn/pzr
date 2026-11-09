#!/usr/bin/env python3
"""Static call census of the shipped client Lua: which engine names (global functions, class-table functions, instance method names) its files can call,
by joining the token sets of static_lua_names.py (.local/ui/static-lua.json) with the server-context surface list. Writes
.local/ui/static-census.json and prints a summary. Names only. The dynamic census (census_report.py) says which of them are really called and how often."""
import collections, json, re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
LUA = ROOT / ".local" / "oracle-install" / "media" / "lua"
PRIORITY = [  # first match decides the area of a method name
	("ui elements", ("zombie.ui.UIElement", "zombie.ui.UIManager", "zombie.ui.NewWindow", "zombie.ui.ObjectTooltip", "zombie.ui.ScrollBar", "zombie.ui.UITextBox2", "zombie.ui.MoodlesUI", "zombie.ui.RadialMenu", "zombie.ui.RadialProgressBar", "zombie.ui.UITransition", "zombie.ui.UI3DModel", "zombie.ui.NewHealthPanel", "zombie.ui.VehicleGauge", "zombie.ui.ActionProgressBar", "zombie.ui.Clock", "zombie.ui.SpeedControls")),
	("fonts and text", ("zombie.ui.TextManager", "zombie.ui.TextDrawObject", "zombie.core.Translator", "zombie.ui.UIFont")),
	("textures and colours", ("zombie.core.textures", "zombie.core.Color", "zombie.core.SpriteRenderer", "zombie.core.opengl", "zombie.core.skinnedmodel.model.Model")),
	("input", ("zombie.input", "zombie.core.input", "Joypad", "org.lwjgl", "zombie.GameKeyboard")),
	("options and core", ("zombie.core.Core", "zombie.core.GameVersion", "zombie.ZomboidFileSystem", "zombie.core.logger", "zombie.options", "zombie.core.PerformanceSettings", "zombie.Lua.LuaManager")),
	("audio", ("fmod", "zombie.SoundManager", "zombie.audio", "zombie.BaseSoundManager")),
	("players and characters", ("zombie.characters", "zombie.iso.IsoPlayer")),
	("items and inventory", ("zombie.inventory", "zombie.scripting", "zombie.entity")),
	("world", ("zombie.iso", "zombie.GameTime", "zombie.erosion", "zombie.vehicles")),
	("network and mods", ("zombie.network", "zombie.gameStates", "zombie.modding", "zombie.core.znet", "zombie.core.raknet")),
	("java utilities", ("java.", "se.krka", "org.joml", "zombie.util")),
]


def area_of(classes):
	best = None
	for rank, (area, prefixes) in enumerate(PRIORITY):
		if any(c.startswith(p) or p in c for c in classes for p in prefixes):
			best = area
			break
	return best or "other"


def main():
	data = json.loads((ROOT / ".local/ui/static-lua.json").read_text())
	meth_classes, gfuncs, tables = collections.defaultdict(set), {}, {}
	for line in (ROOT / ".local/lua-api/surface.txt").read_text().splitlines():
		p = line.split("\t")
		if p[0] == "class" and len(p) > 5:
			for m in p[-1].split(","):
				meth_classes[m].add(p[1])
		elif p[0] == "function":
			gfuncs[p[1]] = p[2] if len(p) > 2 else ""
		elif p[0] == "table" and len(p) > 3:
			tables[p[1]] = (p[2], p[3])
	defined = set()
	for f in LUA.rglob("*.lua"):
		t = f.read_text(errors="replace")
		defined.update(re.findall(r"function\s+(?:[\w.]+[.:])?(\w+)\s*\(", t))
		defined.update(re.findall(r"^\s*(?:local\s+)?[\w.]*?(\w+)\s*=\s*function", t, re.M))
	files = {f: v for f, v in data.items() if f.startswith("client/") or f.startswith("shared/")}
	g_use, m_use = collections.defaultdict(set), collections.defaultdict(set)
	for f, v in files.items():
		top = "/".join(f.split("/")[:3])
		for c in v["calls"]:
			if c in gfuncs:
				g_use[c].add(f)
		for m in v["methods"]:
			if m in meth_classes:
				m_use[m].add(f)
	out = {"globals": {}, "methods": {}}
	for g, fs in g_use.items():
		out["globals"][g] = {"origin": gfuncs[g], "files": len(fs), "area": area_of([]) if False else "global"}
	for m, fs in m_use.items():
		cls = meth_classes[m]
		out["methods"][m] = {"files": len(fs), "classes": len(cls), "area": area_of(cls), "luadef": m in defined}
	(ROOT / ".local/ui/static-census.json").write_text(json.dumps(out))
	byarea = collections.Counter(v["area"] for v in out["methods"].values())
	orig = collections.Counter(v["origin"] for v in out["globals"].values())
	print(len(files), "client and shared files;", len(out["globals"]), "global function names called", dict(orig), ";", len(out["methods"]), "method names called that some class has", dict(byarea))


if __name__ == "__main__":
	main()
