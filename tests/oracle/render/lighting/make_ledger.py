#!/usr/bin/env python3
"""Writes spec/ledger/lighting.tsv (the rows of the lighting research of 2026-11-08) from the table below. Edit the table, run: python3 tests/oracle/render/lighting/make_ledger.py"""
from pathlib import Path

ROOT = Path(__file__).resolve().parents[4]
HEAD = "id\tarea\tbehaviour\ttier\tstatus\tspec\tharness\torigin\tnotes"
S = "render/lighting-sky.md"
G = "render/lighting-grid.md"
T = "render/lighting-sources.md"
D = "render/lighting-draw.md"
V = "render/vision-darkening.md"
W = "render/lighting-switches.md"
H = "tests/oracle/render/lighting/check_lighting_new.py"
ROWS = [
    # sky
    ("render.lighting.sky.001", "The ambient used for the sky light is f + (1 - f) A with f = base(NightDarkness: 0, 0.07, 0.15, 0.25) + 0.075 x moon x night strength; Night Vision raises A below 0.2 to 0.2", "exact", "verified", S, H + " sky", "LS1; 138 of 138 climate rows of lg-probe1 within one byte, with Li10 (87 of 87, 66 of 66) and Li23 (13 of 13)"),
    ("render.lighting.sky.002", "The climate colour is desaturated by desaturation x daylight strength (gray weights 0.3086, 0.6094, 0.082) and blended from white by its alpha before it reaches the squares", "exact", "verified", S, H + " desat", "LS2; run lg-lamp scene r_lg_desat 5 of 5 phases (corrects the colour tests of Li11 that held the desaturation at 0)"),
    ("render.lighting.sky.003", "The sky light of a channel is floor(255 x min(1, 2 x colour factor x ambient)); every open seen square takes it", "exact", "verified", S, H + " sky", "LS3; same 138 rows"),
    ("render.lighting.sky.004", "The interior colour and the in-room ambient variants are not used: the local player counts as outdoors", "exact", "verified", S, "", "LS4; Li11 (interior colour changes no square)"),
    ("render.lighting.sky.005", "The always-day cheat (setAlwaysDayCheat) makes the client read ambient 1, daylight 1, night 0; it needs the climate-manager capability of the role", "exact", "verified", S, "", "LS5; normal solo player: stays off (lgprobe3); debug player: sky 0xe4e4e4 at night, squares 228, cone 309 to 386 squares (lgprobe4)"),
    ("render.lighting.sky.006", "The sky light is packed blue low, red high and read the other way: the climate colour's red and blue reach the squares swapped", "exact", "verified", S, H + " sky", "LS6; Li11; QUIRK Q-proposed (sky colour swap)"),
    ("render.lighting.sky.007", "Lightning: a strike within 7500 units flashes the player for 20 + 80 x strength ticks, linear fade of the colour toward white and ambient and daylight toward 1; the first strike after the client starts does nothing", "statistical", "verified", S, H + " bolt", "LS7, LS-Q1; run lgprobe3: the sky light of 99 of 99 updates of two night strikes equals the law with m = t / 100 exactly; the first strike of a session shows nothing"),
    ("render.lighting.sky.008", "World flares tint the global colour of players in range (green x (1 - 0.5 k lerp), blue x (1 - 0.8 k lerp)) and raise the daylight", "free", "source-only", S, "", "LS8; no flare thrown in the oracle"),
    ("render.lighting.sky.009", "Night-vision goggles (debug only) give ambient 0.8, white colour factor, night 0 and a green full-screen layer", "free", "source-only", S, "", "LS9"),
    ("render.lighting.sky.010", "Cloud, fog, precipitation, wind, global light intensity, night strength and daylight strength do not move square light by themselves", "exact", "verified", S, "tests/oracle/render/check_lighting.py weather", "LS10; Li14 32 of 32"),
    ("render.lighting.sky.011", "The climate numbers and the sky light by hour of the default date (ambient ramp about 5.0 to 6.5 and 22.0 to 23.5, grey 0.31 night colour)", "exact", "verified", S, H + " sky", "LS11; 17 hours x 8 samples"),
    ("render.lighting.sky.012", "In a solo world setTimeOfDay(h) followed by about 600 updates sets the climate of that hour; in the screen oracle's server world the clock must be free or the ambient overridden", "free", "verified", S, "", "LS12; answers the cutout audit's hour-key question"),
    # grid
    ("render.lighting.grid.001", "Per square and player the engine holds the flags, the colour, the dark multiplier and its target, the light level (= the colour's red as a fraction), eight vertex colours and up to six reaching sources", "exact", "verified", G, "tests/oracle/render/lighting/read_probe.py", "LG1; 693 of 693 light levels"),
    ("render.lighting.grid.002", "The sky light is the ground light of every seen open square and is flooded into buildings 16 bytes a step", "exact", "verified", G, "tests/oracle/render/check_lighting.py flow", "LG2; Li19"),
    ("render.lighting.grid.003", "A floor vertex is the largest light of the four squares that share the corner (NW, NE, SE, SW = indices 0 to 3); no light crosses a wall edge to a vertex", "exact", "verified", G, H + " vertex", "LG3; open field 888 of 888; indoors 862 of 900, the 38 are wall-separated"),
    ("render.lighting.grid.004", "The upper four vertices equal the floor four in the open (361 of 361), differ next to walls (346 of 361 in the house)", "exact", "verified", G, "", "LG4"),
    ("render.lighting.grid.005", "Items and characters take the bilinear mix of the four floor vertices at their position", "exact", "source-only", G, "", "LG5; not measured"),
    ("render.lighting.grid.006", "The level factor 0.85 for squares below the player exists only in the old non-chunk refresh; the chunk renderer (default) applies none", "exact", "source-only", G, "", "LG6"),
    ("render.lighting.grid.007", "Light crosses an edge by the object's transmission: shut curtain 0.33 (verified), shut door 0.15, barricade 1 - 0.15 x planks (metal 0, bars 1)", "exact", "source-only", G, "", "LG7; curtain verified (Li19), the door's 0.15 contradicts Li19's 'a shut door stops it': open LG-Q1"),
    ("render.lighting.grid.008", "Engine caps: source colour x 2 held at 1, radius 20, 4 held lights per player, 10 per vehicle, 6 reaching sources per square", "exact", "verified", G, H + " lampcol", "LG8; colour doubling verified, the counts source only"),
    ("render.lighting.grid.009", "Could-see squares within two squares of the player in a facing-dependent list of ten offsets count as can-see", "exact", "source-only", G, H, "LG9; the eight lists are in the checker"),
    ("render.lighting.grid.010", "The engine recomputes at lightFPS (default 15, 5 to 60); a global relight follows any change of sky light, night crossing 0.5, grid power, a source or a building edge", "exact", "source-only", G, "", "LG10; the 100-frame delay is measured (Li10)"),
    ("render.lighting.grid.011", "The dark multiplier of a seen square is 1 (target 1) at every hour; of an unseen square 0 or the edge fraction 0.5, 0.667, 0.75, 0.8 (target 0)", "exact", "verified", G, "", "LG11; 17 hours; two 361-square boxes"),
    ("render.lighting.grid.012", "A square's colour changes in one step: no timed fade-out of explored squares, an entering square goes 0, 0.67, 1 over a few updates", "exact", "verified", G, "", "LG12; day turn 150 frames, night turn every update"),
    # sources
    ("render.lighting.source.002", "A source's colour reaches the squares as min(1, 2 x channel); its radius is held at 20", "exact", "verified", T, H + " lampcol", "LT2; 33 of 33 squares of lg-lamp r_lg_lampcol; corrects Li8's whole-number remark"),
    ("render.lighting.source.003", "1,352 tiles define lights by lightR, lightG, lightB (0 to 255) and LightRadius (1 to 60); 3,682 carry the flag streetlight", "exact", "verified", T, H + " tiles", "LT3; counts from the tile dump"),
    ("render.lighting.source.004", "A tile of type lightswitch with light properties is a lamp (plain source of its own, radius from the tile, default 10); without them it is a room switch", "exact", "verified", T, "tests/oracle/render/lighting/read_l7.py", "LT4; 408 lamps and 328 rooms classified by the tile property"),
    ("render.lighting.source.005", "A room with a switch has one room light per rectangle, one colour (229, 216, 209) over the room, local to the building", "exact", "verified", T, "tests/oracle/render/check_lighting.py roomlight", "LT5; Li17"),
    ("render.lighting.source.006", "A light shines with grid power (before the shut-off: inside or at a building, or a street lamp), a generator or a battery; a street lamp only while night strength >= 0.5", "exact", "verified", T, "", "LT6; street lamp colour (255, 160, 40) measured on the field; night rule 0.77 on, 0.48 off"),
    ("render.lighting.source.007", "Fire (0.61, 0.175, 0) radius 5; fireplace radius floor(1 + 7 min(fuel, 60) / 60), colour (255, 136, 90); television blue", "exact", "verified", T, "tests/oracle/render/check_lighting.py source", "LT7; Li16, Li28; the television is source only"),
    ("render.lighting.source.008", "Held lights: up to 4 emitting items (hands, then attached slots), colour (255, 210, 180), cone law of Li18", "exact", "verified", T, "tests/oracle/render/check_lighting.py heldlight", "LT8; Li18"),
    ("render.lighting.source.009", "Vehicle lights: cone lights per part; light-bar sources radius 8 red and blue", "statistical", "specified", T, "", "LT9; Li25 for headlights; the bar is source only"),
    ("render.lighting.source.010", "Muzzle flash: temporary source, radius 18, 6 lighting frames, colour 0.8k, 0.8k, 0.6k with k = max(0.2, 0.8 night)", "exact", "source-only", T, "", "LT10"),
    ("render.lighting.source.011", "A burning character carries a source (0.61, 0.175, 0) radius 8; a lit player-built lamp a white source with a life from its fuel", "exact", "source-only", T, "", "LT11, LT12"),
    ("render.lighting.source.012", "Sources light unseen squares; a lamp's overlay and a switch need the square seen", "exact", "verified", T, "", "LT14; Li9, Li7"),
    # draw
    ("render.lighting.draw.001", "Floors take the interpolation of four vertex colours (top, right, bottom, left corners = vertices 0, 1, 2, 3)", "exact", "source-only", D, "", "LD1"),
    ("render.lighting.draw.002", "Walls are quads of floor and upper vertices; two corners are nudged x1.045 or x0.955 by comparison", "exact", "source-only", D, "", "LD2; open question LD-Q1 (a wall at uniform light)"),
    ("render.lighting.draw.003", "Ordinary objects and attached sprites take the square's colour", "exact", "verified", D, "tests/oracle/render/check_lighting.py objects", "LD3; Li12"),
    ("render.lighting.draw.004", "Items and corpses take the interpolated colour; wall pieces with NoWallLighting the square's colour", "exact", "source-only", D, "", "LD4, LD5"),
    ("render.lighting.draw.005", "Character model light: smoothed ambient, 1.7 sky fill from two lights, up to four reaching lights at 0.7 faded in 1/60 per frame, torch fallback", "free", "source-only", D, "", "LD8"),
    ("render.lighting.draw.006", "Character shadows have no sun direction or time dependence: pose-shaped quad, alpha x mean square colour x 0.66; objects cast none", "statistical", "specified", D, "", "LD10; silhouette measured in models-scene MS13"),
    ("render.lighting.draw.007", "Lighting debug switches and options: NoLighting white objects, vertex-debug colours, lightFPS, viewConeOpacity, fogQuality; no brightness, contrast or gamma option", "free", "specified", D, "", "LD15"),
    ("render.lighting.draw.008", "A square's chunk picture is redrawn when its colour, multiplier, level or vertex colour changes; no fading", "free", "source-only", D, "", "LD16"),
    # vision darkening
    ("render.vision.dark.001", "A never-seen square has ground 0 and is black with its objects, lit only by sources reaching it", "exact", "verified", V, "tests/oracle/render/lighting/read_probe.py", "VD2; 722 squares + Li1-5"),
    ("render.vision.dark.002", "A seen square keeps its ground light by day and by night, in view or not; no dimming or fade of memory", "exact", "verified", V, "", "VD3; 17 hours and two night boxes (1,266 seen squares at multiplier 1)"),
    ("render.vision.dark.003", "The edge of the seen region reads fractions of the ground (0.5, 0.667, 0.75, 0.8), the vertices take the largest neighbour", "exact", "specified", V, "", "VD4; function not derived"),
    ("render.vision.dark.004", "Why unseen interiors are black in the stock and open in ours: seen flag, ground 0 until seen, polygon, black-out", "exact", "specified", V, "", "VD5; the owner's storage-unit observation"),
    ("render.vision.dark.005", "The vision polygon: shadow behind sight-blocking walls and solids and outside the view cone from the player's exact position, blurred, black overlay 0.022 x viewConeOpacity (0.922 of the picture after the final pass at the default 3); no pixel hidden", "statistical", "verified", V, "", "VD7; nl pair of lg-r_lg_vp_*: shadow region 0.922 (p10 0.916, p90 0.929), inside the cone 1.000; the shape and the depth write are source only"),
    ("render.vision.dark.006", "A tree on the player's square blacks the whole picture", "exact", "source-only", V, "", "VD8"),
    ("render.vision.dark.007", "A far collapsed building is drawn fully black (floors, walls, objects, overlays, characters on it), seen or not", "exact", "verified", V, "tests/oracle/render/lighting/blackout_measure.py", "VD9; lg-bo3: 39 of 39 seen squares black at 8.5 and farther, 91.7 mean luma at 4.3; threshold run lg-bo4"),
    ("render.vision.dark.008", "Characters hidden by the polygon's depth and faded by sight; doors, windows, curtains by the flags", "statistical", "source-only", V, "", "VD10; the fade is verified in cutout-audit"),
    ("render.vision.dark.009", "Traits, the always-day cheat, goggles and options (viewConeOpacity 0 to 5, default 3) in vision", "exact", "specified", V, "", "VD11, VD13"),
    # switches
    ("render.lighting.switch.002", "Room lights: each room's lights-on flag is a Bernoulli(0.25) roll per room per new world from an unseeded generator (0.5 in the newer map format), shared by all its switches, saved with the room", "statistical", "verified", W, "tests/oracle/render/lighting/read_l7.py", "LS-S1, LS-S2; 328 rooms, 62 on (18.9 percent); two worlds at one place agree in 67 of 106 rooms (63 percent, independent draws 62.5)"),
    ("render.lighting.switch.003", "A switch made at chunk load without electricity or grid power forces its room's flag off", "exact", "source-only", W, "", "LS-S3"),
    ("render.lighting.switch.004", "A room light shines when the flag is on and the grid is up or a generator reaches; the flag stays when power is lost", "exact", "verified", W, "", "LS-S4; Li24, E4"),
    ("render.lighting.switch.005", "Lamps start on in every world; they shine when switchable (bulb and electricity around); 16 of 408 do not", "exact", "verified", W, "tests/oracle/render/lighting/read_l7.py", "LS-S5"),
    ("render.lighting.switch.006", "A lamp's overlay shows only for a seen square, an on lamp that can be switched", "exact", "verified", W, "", "LS-S6; Li7"),
    ("render.lighting.switch.007", "Street lamps shine while the night strength is at least 0.5 and the grid is up", "exact", "verified", W, "", "LS-S7; one lamp, four hours"),
    ("render.lighting.switch.008", "Over time: shut-off day and generators change shining, not flags; movable lamps' bulbs burn out (1 in 2,000 an hour after 10,000 minutes at lifespan 2); shooting removes a bulb; battery drain; no flicker; no zombie switching", "statistical", "source-only", W, "", "LS-S9"),
    ("render.lighting.switch.009", "Our engine: only lighting_outdoor lamps start on, no room state, no power, no seen condition, no street lamps, no shut-off", "free", "specified", W, "", "difference list of lighting-switches.md (9 rows)"),
]


def main():
    out = [HEAD]
    for r in ROWS:
        out.append("\t".join([r[0], "render", r[1], r[2], r[3], r[4], r[5], "clean", r[6]]))
    (ROOT / "spec" / "ledger" / "lighting.tsv").write_text("\n".join(out) + "\n")
    print(len(ROWS), "rows")


main()
