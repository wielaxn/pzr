#!/usr/bin/env python3
"""Joins the call census (.local/ui/census-full.tsv, made by census_report.py) with the server-context surface list (.local/lua-api/surface.txt) and the
names our Lua host implements today (.local/ui/impl-methods.json, made by impl_names.py), and writes spec/ui/call-census.md (names and counts only).

Status of a census name: `impl` (a hand-written implementation in pz-lua-api: real or an accepted no-op), `list` (in the server-context list: a
placeholder in our host, it logs 'not implemented yet'), `new` (not in the server-context list at all: a name only the client context has, or a
class that the dedicated server does not expose)."""
import collections, json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
SKIP_PHASES = ("boot", "start", "end")
# Lua callbacks that the engine itself invokes on interface tables (the others the wrapper watched are Lua-to-Lua calls and stay in the tsv only)
ENGINE_CALLBACKS = {"prerender", "render", "update", "onResize", "onMouseDown", "onMouseUp", "onMouseMove", "onMouseMoveOutside", "onMouseUpOutside",
	"onMouseDownOutside", "onMouseWheel", "onRightMouseDown", "onRightMouseUp", "onRightMouseDownOutside", "onRightMouseUpOutside",
	"onMouseDoubleClick", "onFocus", "onScrollPosChanged"}
AREAS = [  # (area, substrings of the class name or global name)
	("fonts and text", ("TextManager", "getTextManager", "UIFont", "zombie.ui.TextDraw", "zombie.core.Translator", "getText", "getTextOrNull", "getTextManager")),
	("ui elements", ("zombie.ui.UIElement", "zombie.ui.UIManager", "ISUI", "zombie.ui.NewWindow", "zombie.ui.ObjectTooltip", "zombie.ui.ScrollBar", "zombie.ui.UITextBox", "zombie.ui.TextBox", "zombie.ui.Modal", "zombie.ui.RadialMenu", "zombie.ui.ActionProgressBar", "zombie.ui.MoodlesUI", "zombie.ui.UI3DModel", "zombie.ui.UIDialogue", "zombie.ui.UIDebug", "zombie.ui.", "UIManager", "UIElement", "UITransition")),
	("textures and drawing", ("Texture", "SpriteRenderer", "IndieGL", "getTexture", "ColorInfo", "Color", "ImageData", "zombie.core.textures", "zombie.core.skinnedmodel")),
	("input", ("getMouse", "isKey", "isJoypad", "getJoypad", "Mouse", "Keyboard", "Joypad", "Gamepad", "Input", "isKey", "getMouse", "KeyBind", "Key")),
	("options and core", ("zombie.core.Core", "getCore", "Options", "Sandbox", "GameVersion", "Language", "ZomboidFileSystem", "getFile", "Reader", "Writer")),
	("audio", ("Sound", "Audio", "fmod", "Music", "Emitter")),
	("players and characters", ("getPlayer", "getNumActivePlayers", "zombie.characters", "IsoPlayer", "IsoGameCharacter", "getPlayer", "getSpecificPlayer", "BodyDamage", "Stats", "Moodle", "Perk", "Xp")),
	("items and inventory", ("zombie.inventory", "ItemContainer", "InventoryItem", "ScriptManager", "scripting", "Recipe", "Craft", "Fluid", "entity")),
	("world", ("zombie.vehicles", "zombie.radio", "MapObjects", "BodyPartType", "zombie.randomizedWorld", "zombie.globalObjects", "zombie.worldMap", "zombie.iso", "IsoCell", "IsoWorld", "IsoObject", "GameTime", "Climate", "getCell", "getWorld", "Calendar")),
	("network and mods", ("zombie.network", "ActiveMods", "isClient", "isServer", "Steam", "Workshop", "MapDefinitions")),
	("java utilities", ("java.", "ArrayList", "HashMap", "se.krka", "KahluaTable", "Vector")),
]


def where_of(phases):
	"""Letters: M menu and options screens, N the new-game screens, L the load of the world, H in the game."""
	letters = set()
	for ph in phases:
		if ph.startswith(("menu", "options")):
			letters.add("M")
		elif ph.startswith(("newgame", "screen_")):
			letters.add("N")
		elif ph == "world_boot":
			letters.add("L")
		else:
			letters.add("H")
	return "".join(sorted(letters))


def area_of(group, cls, name):
	if group == "L":
		return "library (string, table, math, os)"
	if group == "C":
		return "Lua callbacks the engine invokes"
	key = f"{cls} {name}"
	for area, subs in AREAS:
		if any(s in key for s in subs):
			return area
	return "other"


def load_surface():
	classes, funcs, tables = collections.defaultdict(set), set(), {}
	for line in (ROOT / ".local/lua-api/surface.txt").read_text().splitlines():
		p = line.split("\t")
		if p[0] == "class" and len(p) > 5:
			classes[p[1].replace("interface ", "")] = set(p[-1].split(","))
		elif p[0] == "function":
			funcs.add(p[1])
		elif p[0] == "table" and len(p) > 3:
			tables[p[1]] = (p[2].replace("interface ", ""), p[3])
	return classes, funcs, tables


def screen_table(rows, head, phases):
	"""Per phase: frames, wall time, distinct engine names called, engine calls per frame (instance methods, class-table functions, global functions)."""
	info = {}
	for l in (ROOT / ".local/ui/census-phases.tsv").read_text().splitlines()[1:]:
		ph, fr, ms = l.split("\t")
		info[ph] = (fr, ms)
	result = []
	for i, ph in enumerate(phases):
		if any(ph.startswith(s) for s in SKIP_PHASES):
			continue
		sel = [r for r in rows if r[0] in "MSG"]
		vals = [float(r[4 + i]) for r in sel]
		result.append((ph, info[ph][0], info[ph][1], sum(1 for v in vals if v > 0), sum(vals)))
	return result


def short_to_long(tables):
	return {short: long for short, (long, _) in tables.items()}


def spec_words():
	"""Words of the interface specs (their own files) and of every other spec and design document: which spec names an engine name."""
	import re
	def words(patterns, skip_map):
		found = set()
		for pat in patterns:
			for f in ROOT.glob(pat):
				if "call-census" in f.name or (skip_map and f.name.startswith("map-")):
					continue
				found |= set(re.findall(r"[A-Za-z_][A-Za-z0-9_]*", f.read_text(errors="replace")))
		return found
	return words(["spec/ui/*.md"], True), words(["spec/**/*.md", "spec/**/*.tsv", "docs/**/*.md"], False)


def write_md(out, phases, events, screens):
	"""spec/ui/call-census.md: counts of names per group and status, then one table per area. Names and numbers only."""
	lines = ["# Call census of the interface Lua: the engine names it calls, per screen", "",
		"Ledger ids: ui.census.*. Tier: exact for names, statistical for counts. Pinned build: 42.22. Provenance: spec/PROVENANCE.md, entry spec/ui/call-census.md.", "",
		"## How it was taken", "",
		"The stock client ran under the oracle (`tools/oracle/ui_oracle.py --census`, mod `tools/oracle_mod/client_mods/pzr_ui`, scripts `tests/oracle/ui/census_menu.lua` and `census_world.lua`, run " + (ROOT / ".local/ui/census-run.txt").read_text().strip() + "): "
		"at load the mod replaces every function in the instance-method tables of all exposed classes, in the class tables, among the global functions, in the string, table, math and os libraries, and the Lua callbacks the engine invokes on interface tables (a defined list of names on every global table with a type name), by a wrapper that counts the call and records the kinds of the first calls' arguments; every event gets a counting listener. "
		"A scripted visit (real mouse and keyboard events through the display) goes through the main menu, the options screen with each of its seven pages, the new-game screens, the loading of the world, the HUD, the inventory with a tooltip, a context menu, a drag, equipment, the crafting window, the health and character windows (five views), the world map, a dialog, the pause menu and walking. "
		"The visit was run three times (the world differs a little between runs: 1,601, 1,593 and 1,434 engine names in single runs); the table is the union of the three, and the counts per frame are the sums of calls over the sums of frames. "
		"The counts of each stretch are written when the next begins. The wrappers did not change the frame rate (60 frames per second in the HUD with them, 60 without: baseline probes fps_menu and fps_world), so counts per frame are the counts of an unwrapped game.", "",
		"Limits. (1) Base functions of the Lua language (pairs, ipairs, type, tostring, pcall, select, setmetatable and the like) are not wrapped, because wrapping them changes behaviour; they are used by every file. (2) A name the shipped Lua copied into a local before the mod loaded is not seen; the mod loads after every shipped file, so only such copies made at load time are missed. (3) A method is counted under the class of the receiver, not the class that declares it. (4) The Lua callbacks are counted whenever they run, including calls from one Lua function to another (the engine's own calls and Lua calling Lua are not told apart). (5) The probe mod's own file output and polling calls are left out. (6) Only these screens were visited; screens not listed (multiplayer, mods, workshop, challenges, the many debug windows, radio and vehicle windows, controller menus) are not in the table; the static name list of the shipped Lua (`tests/oracle/ui/static_census.py`, 591 global function names and 4,442 method names that some class has, over 1,101 client and shared files) bounds what else could be called.", ""]
	lines += ["## Screens measured", "", "| phase | frames | wall ms | engine names called | engine calls per frame |", "|---|---|---|---|---|"]
	for ph, fr, ms, distinct, perframe in screens:
		lines.append(f"| {ph} | {fr} | {ms} | {distinct} | {perframe:.0f} |")
	lines.append("")
	lua_globals = sum(1 for o in out if o[1] == "G" and o[7] == "lua")
	out = [o for o in out if not (o[1] == "G" and o[7] == "lua")]
	by_group = collections.Counter((o[1], o[7]) for o in out)
	names = len(out)
	lines.append("Distinct names called on at least one screen: " + str(names) + ". Status: `impl` = a hand-written implementation exists in the Lua host today; `list` = the name is in the server-context list (a placeholder that logs and returns nothing); `new` = not in that list (client context only, or a class the dedicated server does not expose); `lua` = a Lua library function or a Lua callback (no engine class). Columns: group (M instance method of the receiver's class, S class-table function, G global function, L library, C Lua callback the engine invokes), class, name, screens (number of measured screens, of {}), highest calls per frame on any screen, status.".format(len([p for p in phases if not any(p.startswith(s) for s in SKIP_PHASES)])))
	lines.append("")
	lines.append(f"{lua_globals} global functions that the shipped Lua itself defines were also called by the wrappers; they are not engine names and are left out of the tables.")
	lines.append("")
	lines.append("| group | status | names |")
	lines.append("|---|---|---|")
	for (g, st), n in sorted(by_group.items()):
		lines.append(f"| {g} | {st} | {n} |")
	lines.append("")
	ui_words, other_words = spec_words()
	by_area = collections.defaultdict(list)
	for o in out:
		by_area[o[0]].append(o)
	named = collections.Counter("ui" if o[3] in ui_words else ("other" if o[3] in other_words else "none") for o in out if o[1] in "MSG")
	lines.append("Named in a specification: " + ", ".join(f"{k} {v}" for k, v in sorted(named.items())) + " of the engine names (`ui` = in a file of spec/ui, `other` = only in another spec or design document, `none` = in no specification; the `none` names are mostly getters of the simulation that the HUD reads, whose behaviour the simulation specs describe by concept).")
	lines.append("")
	for area in sorted(by_area, key=lambda a: -len(by_area[a])):
		rows = sorted(by_area[area], key=lambda o: (-o[5], -o[6], o[3]))
		lines += [f"## {area} ({len(rows)} names)", "", "| g | class | name | screens | where | max/frame | status | spec |", "|---|---|---|---|---|---|---|---|"]
		for a, g, cls, name, total, nscreens, peak, status, where in rows:
			lines.append(f"| {g} | {cls} | {name} | {nscreens} | {where} | {peak:.2f} | {status} | {'ui' if name in ui_words else ('other' if name in other_words else '-')} |")
		lines.append("")
	lines += ["## Events", "", "| event | screens | max/frame | kinds |", "|---|---|---|---|"]
	for e in events:
		lines.append("| " + " | ".join(e) + " |")
	return "\n".join(lines) + "\n"


def lua_defined_globals():
	"""Names the shipped Lua defines as global functions (not engine names): `function name(` at the start of a line or `name = function`."""
	import re
	names = set()
	for f in (ROOT / ".local/oracle-install/media/lua").rglob("*.lua"):
		t = f.read_text(errors="replace")
		names.update(re.findall(r"^function\s+(\w+)\s*\(", t, re.M))
		names.update(re.findall(r"^(\w+)\s*=\s*function", t, re.M))
	return names


def main():
	classes, funcs, tables = load_surface()
	lua_defined = lua_defined_globals()
	long_of = short_to_long(tables)
	impl = json.loads((ROOT / ".local/ui/impl-methods.json").read_text())
	rows = [l.split("\t") for l in (ROOT / ".local/ui/census-full.tsv").read_text().splitlines()]
	head, rows = rows[0], rows[1:]
	phases = [h for h in head[4:-1]]
	use = [p for p in phases if not any(p.startswith(s) for s in SKIP_PHASES)]
	out = []
	for r in rows:
		group, cls, name, total = r[0], r[1], r[2], int(r[3])
		per = {ph: float(v) for ph, v in zip(phases, r[4:-1])}
		screens = [ph for ph in use if per[ph] > 0]
		if not screens:
			continue
		status = "new"
		if group == "M":
			if name in impl.get(cls, {}):
				status = "impl"
			elif cls in classes and name in classes[cls]:
				status = "list"
		elif group == "G":
			status = "list" if name in funcs else ("lua" if name in lua_defined else "new")
		elif group == "S":
			if name in impl.get(long_of.get(cls, ""), {}):
				status = "impl"
			else:
				status = "list" if any(m.split(":")[0] == name for m in tables.get(cls, ("", ""))[1].split(",")) else "new"
		elif group in ("L", "C"):
			status = "lua"
			if group == "C" and name not in ENGINE_CALLBACKS:
				continue
		out.append((area_of(group, cls, name), group, cls, name, total, len(screens), max(per[p] for p in use), status, where_of(screens)))
	(ROOT / ".local/ui/census-status.json").write_text(json.dumps(out))
	events = []
	ev_rows = [l.split("\t") for l in (ROOT / ".local/ui/census-events.tsv").read_text().splitlines()]
	eh, ev_rows = ev_rows[0], ev_rows[1:]
	for r in ev_rows:
		per = {ph: float(v) for ph, v in zip(eh[2:-1], r[2:-1])}
		shown = [ph for ph in eh[2:-1] if not any(ph.startswith(s) for s in SKIP_PHASES) and per[ph] > 0]
		if shown:
			events.append((r[0], str(len(shown)), f"{max(per[p] for p in shown):.2f}", r[-1].replace("|", "/")))
	screens = screen_table(rows, head, phases)
	(ROOT / "spec/ui/call-census.md").write_text(write_md(out, phases, events, screens))
	by = collections.Counter((o[1], o[7]) for o in out)
	print(len(out), "names called on at least one screen;", dict(by))


if __name__ == "__main__":
	main()
