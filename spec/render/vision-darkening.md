# Vision darkening: what the player cannot see is dark

DRAFT 2026-11-08 (spec writer, Track C output; class E read, see `spec/PROVENANCE.md`, entry `spec/render/vision-darkening.md`). Owner question of 2026-11-08: "squares the player cannot see are dark in the stock; the storage units' interiors are visible in ours". This file collects every mechanism that darkens or hides what the
player does not see, and what the pictures show. The geometry of the flags is in `vision.md` (V1 to V34), `visibility.md`, `cutaway.md` and `cutout-audit.md`; the light numbers in `lighting.md`, `lighting-grid.md`, `lighting-sky.md`.

Ledger ids: render.vision.dark.001 to render.vision.dark.014 (`spec/ledger/lighting.tsv`).
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`).

## Behaviour

Five separate mechanisms, drawn in this order of effect on a square the player cannot see:
1. **Never seen: no ground light** (VD2). The square, its floor, its walls and everything standing on it are black, except for light sources (lamps, fires, torches) that reach it.
2. **Seen once: the memory** (VD3). The square keeps its ground light from then on (by day and by night) as long as its chunk is loaded; there is no fade and no extra dimming of remembered squares.
3. **The vision polygon** (VD7): every frame a shadow is cast from the player's exact position, behind every wall piece and solid square and outside the view cone, with a soft edge; what lies in it is darkened by about 7 percent (the source also makes later-drawn objects there fail the depth test). It is a faint overlay, not black: the black of unseen squares is VD2, the black of far buildings VD9.
4. **Black-out of a far collapsed building** (VD9): the whole inside of a building that the camera has cut open, more than a few squares away, is drawn black, seen or not.
5. **Characters and doors, windows and curtains** fade by the same flags (`cutout-audit.md` CO-M, CO-O2).
The darkness of the player's eyes (the cone's width) is `vision.md` V16 and `lighting.md` Li22.

## Inputs

The player's flags per square (`vision.md`), the player's exact position and facing, the vision cone value (V16), the building and room of the squares, the set of collapsed buildings (`cutaway.md` C6, C7), the sky light (`lighting-sky.md`), the sources, the client option `viewConeOpacity`.

## Outputs

The colour of every square and vertex (LG1, LG3), the polygon's shadow picture, and the set of black squares.

## Rules

VD1. **Flags.** `isCanSee`, `isCouldSee`, `getSeen` per square and player (`vision.md` V5 to V8, V20, V23 to V34). **A square is seen from the first frame it is can-see and stays seen until its chunk unloads; in single player the memory is saved with the chunk.** The squares just ahead of the player count as can-see (LG9).
VD2. **Never seen: ground light 0.** A square whose seen flag is 0 gets no sky light and no flow from the neighbouring rooms (`lighting.md` Li9: "the ground light is carried only by squares that were seen"); its light is the maximum of the sources that reach it (a lamp lights an unseen square; Li9). So, outdoors by day, every square outside the cone that the player has not looked at is black (`lighting.md` Li3, Li5), and
     the black stops at the edge of the memory. Verified: Li1 to Li5 and the 722 squares of the new probe (open field and house, `lg-probe1`): every unseen square had light 0 or an edge fraction (VD4) except the lit-by-source ones; every seen square had the sky light or the flow (VD3).
VD3. **Seen: the ground light stays, day and night, in view or not.** A seen outdoor square has the full ground light (`lighting-sky.md` LS3) whether it is in the cone, could be seen, or is behind a wall now; a seen indoor square has the flowed light (`lighting.md` Li19: the ground less 16 per step) whether or not the player is in the room. Measured (probe `lg-probe1`, 17 hours, the seen square two squares behind
     the player): the colour followed the ground law at every hour; its multiplier and target (`getDarkMulti`, `getTargetDarkMulti`) were 1 and 1 at every hour; the 29 seen outdoor squares that were not can-see (15 of them not even could-see, behind the house) read the full ground; the 8 seen indoor squares that were not can-see read 0.81 to 0.94 (the flow). Turning the player so that squares leave the cone changed no colour (7 squares,
     150 frames after the turn). **There is no timer, no per-frame fade and no "explored squares darken" rule in the stock light**; what looks like fading memory in the stock picture is the polygon (VD7) and, for rooms, the black-out (VD9). Night: see "Measured (night)".
VD4. **The edge of the seen region (the gradient).** An unseen square that touches seen ones reads a fraction of the ground: one half, two thirds, three quarters or four fifths (`lighting.md` Li2, V8), and its floor corners take the largest of the squares around them (LG3), so on the ground the seen region ends in a ramp of about one square. The fractions depend on the squares around (not simply on the number of seen
     neighbours: 8 of 8-neighbour counts give two or three different fractions); not derived. In the open field of `lg-probe1` (361 squares, facing east) 9 squares read 0.5, 9 read 0.667, 2 read 0.75 and the rest 0 or 1. Status: measured; function not derived (an implementation takes the fractions from the engine's own rule, so a faithful port needs the flags and an oracle comparison, `check_lighting_new.py` section `dm`).
VD5. **Why the storage units (and every unlit building) show black in the stock and open in ours.** A building the camera cuts open (its roof not drawn, its walls cut down: `cutaway.md` C6, C7) shows its inside only for the squares the player has seen; the squares of the rooms behind walls and closed doors are unseen (the walls block sight, `vision.md` V1), so by VD2 they are black, and by VD7 they are
     in the shadow of the walls even when seen earlier. **Our renderer has no seen/unseen model**: it draws the floors and objects of every cut-open room at full colour. An implementation must (a) keep the seen flag per square and player (VD1), (b) draw squares with the light of VD2/VD3 (ground 0 until seen), (c) cast the vision polygon (VD7), and (d) black out far collapsed buildings (VD9).
VD6. **The cone and the circle** are `vision.md` V15 to V19, V26 to V28 and V16b to V16g; their darkness term uses the brightness of the player's square and the square ahead (`lighting.md` Li22). The vision polygon of VD7 uses the same cone value (it is the cone the polygon casts its outside shadow for).
VD7. **The vision polygon.** Every frame, for the camera character's level, the stock computes a shadow region from the character's exact position (x, y as fractions, not the square's centre): (a) the **outside of the view cone**: the sector between the two cone edges that lies behind the player, i.e. everything outside the angle `acos(-cone)` either side of the look direction (the same cone as the can-see flag), (b) for every wall piece that blocks sight
     (a square edge on its north or west side across which `vision.md` V1 blocks) in the loaded area, and every solid square or sight-blocking tree, a shadow region behind it as seen from the player (the region swept by the rays through its end points, to the edge of the loaded area; for a solid square only the two edges that face away from the player's side are used), unions and cut at the loaded-area border; (c) if the player stands on a square that holds a sight-blocking tree
     the whole screen is shadow. Wall pieces and squares that lie wholly outside the cone are skipped. The result is drawn into a half-resolution mask with a value that grows with the distance from the player (`0.015` per square, saturating at 1 at 67 squares), then blurred by a 5 by 5 box filter whose spread grows from 2 pixels near the player to 16 pixels (at zoom 1, scaled by `1/zoom`) beyond a quarter of that distance, and drawn over the frame as black
     with alpha `0.022 x viewConeOpacity x edge value` (`viewConeOpacity` 0 to 5, default 3, file-only option, so up to `0.066`), the edge value being 0 at the shadow's border and 1 inside. The polygon writes its own depth, so by the source objects drawn after it that lie in its shadow (translucent objects and characters on that level) would fail the depth test; **this is not visible in the pictures** (the characters and objects in the yard phase are drawn in the shadow of the polygon in
     the stock frames; see the measured section: no pixel hidden with the lighting off). It is drawn once per frame, only for the level of the camera character, after the floors, shadows and rain splashes and before translucent objects. In a normal client the option that switches it is its default (on). Source: class E read and the shader files (class A) read as data. Oracle: runs `lg-r_lg_vp_*` (visible player, polygon on and off, lighting on and off, same phases, fresh worlds). Status: the darkening verified (7.8 percent), the shape source only.
VD8. **A tree on the player's square** that blocks sight blacks the whole picture (the polygon's full-screen shadow); the squares' own flags are unchanged. Source: class E read; not measured (`vision.md` V21d, `unconfirmed`).
VD9. **Black-out of a far collapsed building.** Each frame the stock takes the buildings the camera has collapsed (`cutaway.md` C6: no roof, walls cut) and, for each, the distance from the camera character's position to the building's nearest point: a building whose nearest room is more than **10 squares** away (squared distance over 100) is *blacked out*, one nearer is lit again (no hysteresis). A blacked-out building draws every floor, wall, object, overlay, attached sprite and blood splat of its squares with the colour times 0 (black), a character standing on one is lit by
     no light and an ambient times 0, an item on the floor of one likewise; the black is complete for squares the player has seen too. The shipped Lua never changes the fade (the Lua function `configRoomFade(seconds, percent)` exists, default fade 100 percent: the room fade of "rooms the player is not in" and its 0.8 s duration are dead options). Source: class E read, `cutout-audit.md` CO-L4.
     **Oracle (runs `lg-bo3`, `lg-bo4`; scenes `r_lg_bo`, `r_lg_bo_b`; the player at growing distances north-west of house_a on the diagonal through (10695, 9380), the interior squares seen from inside before; zoom 2.5 so that the house is on screen):** of the 39 seen, lit squares of house_a, the mean luma of the floor patches was 89.4 inside and 91.7, 91.6 and 91.4 with the player 5.7, 7.1 and 8.5 squares from the nearest room of the building, and
     **0.0 (every square black) at 9.9, 11.3, 12.7 and 14.2 squares**. The source measures the distance to the nearest *room* of the building (the room rectangles start inside the outer walls; the distances here are to the nearest room square of the sidecar's `cuts` rows), so the threshold of 10 squares of the source is bracketed between 8.5 and 9.9 squares (within 0.1 of 10 for the black phase). The luma has only two values, about 91 and 0: no ramp, no
     fade (the room fade is off, as the shipped Lua leaves it). Status: verified (the black-out exists and its threshold agrees with 10 squares to the nearest room).
VD10. **Who else is hidden.** Characters and animals fade by sight (`cutout-audit.md` CO-M1: up 0.07 per tick (twice in a room, half short-sighted, one and a half eagle-eyed), down 0.02; target 0 when not can-see and farther than the detection range 3.5 or not could-see), and the polygon (VD7) darkens them by about 7 percent when they stand in its shadow (by the source the depth test would hide objects drawn after it: not seen in the pictures).
     Doors, windows and curtains of cut walls take their targets from the flags and the dark multiplier (`cutout-audit.md` CO-O2, CO-O3). Items on the floor of an unseen square are black like the floor (LD5). The shadows of characters darken with their square (LD10). Status: source for the polygon's depth effect on characters; the fade is verified in the audit.
VD11. **Traits and cheats.** Night Vision: the cone's darkness term gets `+ 36 x (1 - daylight)` and the ambient floor 0.2 (`lighting-sky.md` LS1; Li23); Eagle Eyed `+ 36 x daylight` of the cone (Li22), nothing else; Short Sighted: the can-see test uses a smaller radius (`vision.md` V18) and the fade speed is halved (VD10). The always-day cheat (`lighting-sky.md` LS5; needs the climate-manager capability) sets ambient, daylight and night to full day for the client: the cone's
     darkness term is 0 (can-see squares 309 to 386 at night in the box of `lgprobe4`) and seen squares read 228 at night (the colour factor stays), 255 by day; unseen squares stay black. Night-vision goggles (debug only) give ambient 0.8 and no colour factor (LS9).
VD12. **Ghost mode and death.** A player whose character is dead, or a reanimated corpse's view, sees everything: every square seen, could-see and can-see (`vision.md` V20). A ghost-mode (hidden admin) player: the flags are computed as for a living one for the lighting; the stock's own "explored room" marks are not set on the server. Source: class E read.
VD13. **Options.** `viewConeOpacity` (0 to 5, default 3; `options.ini`, no menu entry) scales the polygon's alpha (VD7; 0 removes the visible darkening but not the depth effect). The debug option for the polygon exists in the debug menu only; outside debug mode its default (on) holds. There is no option for brightness, contrast, gamma or night vision strength in 42.22 (the only brightness option is the world map's); the sandbox option `NightDarkness` moves the
      ground light (`lighting-sky.md` LS1).
VD14. **Split screen.** Each local player has his own flags, polygon and black-out set; the sandbox shares one cone-darkness smoothing between players (`vision.md` V16c). Not measured.

## Measured (night)

Run `lgprobe2` (solo world, the open field north of town at hour 1, night strength 1, ground (47, 47, 47)): in the box of 29 by 29 squares facing east and then west (two dumps): **every seen square (444 and 822 squares) kept its ground (47, 47, 47) or the lamp light on it, with the multiplier 1 and target 1, in view or not**; the squares not seen read (0, 0, 0) unless a street lamp reached them
(then the lamp's colour alone: (83, 52, 23), (132, 82, 31): the blue stays below the ground's 47 because the ground is not carried by an unseen square, Li9); the unseen squares at the cone's edge read 0.5 and 0.67 of the lamp's or the ground's value. **Turning the player (every update, 4 squares): a never-seen square that entered the cone went (0, 0, 0) with multiplier 0, then 0.67 of its value for 4 updates, then its full value at the
update the seen flag was set (update 41 for the square 5 east and 5 south, 25 for the one 8 west); a seen square that left the cone lost can-see at update 17 and kept its colour and multiplier 1.** In the house (hour 1, the player inside facing south, 625 squares): the seen squares of the lit room read (224, ...) = the room light of Li17 and the seen squares outdoors their ground or lamp; the 43 unseen indoor squares and the 336 unseen outdoor
squares read 0; so inside a building at night the unseen rooms are black exactly as by day (VD5). Remembered squares are therefore as bright at night as in view (the stock has no "dim memory"), which is the main difference between what an implementer might expect and the pictures; what darkens them in the picture is the polygon (VD7).

## Measured (polygon)

Four runs of the same three phases (`room`: the player in the living room of a house, `door`: in the doorway, `yard`: in a yard next to a house; a visible player; fresh world each; scenes `r_lg_vp_on_lit`, `_off_lit`, `_on_nl`, `_off_nl`, the debug options set for the polygon and for the lighting). **With the lighting off, so that the squares' own light cannot differ** (`nl` pair): in the yard phase the open ground that lies in the polygon's shadow
(outside the cone and behind the house) is **0.922 of the picture without the polygon** (median over 17,667 and 45,332 pixels in two regions; the 10th and 90th percentiles 0.916 and 0.929), the same ground inside the cone 1.000; in the room and doorway phases the regions outside the cone read 0.983 to 1.000. The overlay `1 - 0.022 x 3 = 0.934` of the source becomes 0.922 after the final pass's contrast curve (`final-pass.md` F1); no pixel was hidden
(the pixels that are black with and bright without are 41, 45 and 43 per picture: the player's own body). The pair with the lighting on differed by 32,874 pixels in the yard phase (black with the polygon, bright without) **but these are squares one run had seen and the other had not** (fresh worlds, the look-around timing): memory differences, not the polygon; so the pairs must be taken from one world (a scene with the option switched in a later phase: open `render.vision.dark.005`).
The ratio picture (`ratio_yard.png` of the scratchpad) shows the darkened region as one flat grey with soft borders at the walls' shadow lines and the cone's edge.

## Measured (black-out)

`python3 tests/oracle/render/lighting/blackout_measure.py lg-bo3` and `... lg-bo4 r_lg_bo_b` print the table of VD9 (distance, squares on screen, mean luma, dark share). Distances to the nearest room square: 5.7, 7.1, 8.5 (lit, mean luma 91.7, 91.6, 91.4) and 9.9, 11.3, 12.7, 14.2 (black, luma 0.0).

## Edge cases

- Squares in the polygon's shadow that were seen keep their light (VD3): the shadow is the polygon's own, not the light's. A square that is lit by a lamp and in the shadow is darkened by the polygon only.
- Zoom changes the blur width (VD7); the polygon is dirty when the zoom changes.
- Buildings that are not collapsed (the player's roof-covered neighbours behind him) are never blacked out.

## Randomness

None.

## Lua-visible API

`IsoGridSquare:isCanSee(playerIndex)`, `isCouldSee`, `getSeen`, `isSeen`, `setIsSeen`, `getDarkMulti`, `getTargetDarkMulti`, `getLightInfo`, `getVertLight`; `IsoPlayer:isGhostMode`, `setAlwaysDayCheat`; `configRoomFade(seconds, percent)` (global; the black-out's room fade, default off); the debug option of the vision polygon through `getDebugOptions():setBoolean(name, value)` (its name is in the scene files `r_lg_vp_*` under `debug_options`);
`IsoGameCharacter:CanSee`, `Seen`, `TestVision`; `LosUtil.lineClear`.

## Harness

`python3 tests/oracle/render/lighting/blackout_measure.py RUN` (VD9), `check_lighting_new.py` sections `blackout`, `polygon`. Our version: the same scenes (`r_lg_bo`, `r_lg_vp_*`) rendered by our renderer, compared with the stock frames: luma of the seen interior squares by distance, and the polygon's on/off picture difference over the unmasked pixels.

## The polygon as built (Track P addendum, 2026-11-11; `origin: ported`, class E read: yes)

Corrections to VD7, from the source and confirmed by stock pictures (stock numbers beat the source where they disagree: none did):
- **No blur.** The soft edge and the "spread from 2 to 16 pixels" of VD7 are not in the picture. The mask is drawn at half the window's resolution and every window pixel reads the texel under it; a floor pixel in the shadow is darkened by `0.022 x viewConeOpacity` (0.066 at the default), a pixel outside by nothing. The transition at a vertical shadow border measured 4 pixels wide (0.918 to 1.001 over two samples); the slanted borders of the first oracle read as soft because the ratio was averaged over rows.
- **What it darkens.** Only the floor pixels of the camera character's level: the pixels of anything drawn over the floor (objects, walls, characters) keep their colour, because the polygon is tested against the depth the floors leave and objects are nearer. The picture of the ratio of the polygon pair shows floors dark and furniture, walls and grass blades unchanged.
- **Walls.** For every square that is not solid, the edge to its north neighbour and the edge to its west neighbour count as a wall where sight does not pass them; a solid or sight-blocking neighbour makes that edge a wall too. The shadow of an edge is the quad between it and its two ends pushed 70 squares away from the player.
- **Solid squares** (and trees that block sight): the two edges that face the player each cast a shadow, so the square itself and what lies behind it are shadowed (VD7's "edges that face away" was wrong).
- **Outside the cone**: a fan from the player's exact position between the two rays at the cone's half angle either side of the look direction, out to the edge of the loaded area. The half angle is `acos` of the cone's cosine threshold (`vision.md` V27).
- **A sight-blocking tree on the player's square** shadows the whole screen (source only, not built: D191).
- The polygon is made for the camera character's level, from the camera character's position and look angle, every frame the player moves, turns or the cone changes.
