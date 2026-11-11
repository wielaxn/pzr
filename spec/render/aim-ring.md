# The aim marker: the ring on the ground at the aim point, and the reticle that replaces it for an aimed firearm

Ledger ids: render.aimring.* (rows in `spec/ledger/render.tsv`)          Tier: exact for the place, the size at zoom 1, the colour rule and the alpha table (pixels of 1280 by 720 stock frames); the other zoom levels, the reticle's spread and the controller are marked
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)
Provenance: `spec/PROVENANCE.md`, entry "spec/render/aim-ring.md". Companions: [player-aiming](../sim/player-aiming.md) (the aiming flag: AIM-A, the pointer pair AIM-F4), [camera](camera.md) (P3a, P10 the pointer pair, K9 the 1/Z size of the marker, F: the zoom),
[final-pass](final-pass.md) (the colour curve the marker is drawn after), [tree-fade](tree-fade.md) TF7 and [camera](camera.md) P9 (the other thing that is drawn at the aim point: a see-through mask, not this marker), [ui/options](../ui/options.md) (the option screen).

Written by a spec writer who **read the decompiled source (class E)** to find how the marker is made and which options it reads (class E read: yes; paths in the gitignored `.local/class-e-reads/aim-ring-2026-11-10.txt`), and then **confirmed each rule that the pictures can show with the
stock client**, real mouse and key events on the hidden display, frames grabbed from the running window (the world is not paused, since a paused world draws no marker, AR3; one paused frame is the proof): runs `aimring-20261111T030847Z-7fbe41` (script `tests/oracle/player/aiming/aim_ring.lua`, checker `check_aim_ring.py`; 36 frames), `aimreticle-20261111T031253Z-012d70`
(`aim_reticle.lua`) and `aimmisc-20261111T034239Z-dd117c` (`aim_ring_misc.lua`); goldens in `.local/golden/render/aim-ring/`. Each rule says how it is known: **measured** (frame numbers), **data** (the install's texture and shader, read as data), **source only** (read, not reproduced: unconfirmed).

## The answer in short

1. **The ring on the ground is the lower end of one picture: a thin vertical pole that stands on a small ellipse.** The install's picture `media/ui/isocursor.png` (128 by 256 pixels) holds a 2 pixel wide pole that starts 3 pixels below the picture's middle and ends 101 pixels below it, standing in the middle of an ellipse 28 pixels wide
   and 14 high whose centre is 101 pixels below the picture's middle. The picture is centred on the pointer pair of [camera](camera.md) P10: so the pole's top is at the pointer and the ring is **101 pixels (at zoom 1) below the pointer**, where the player's feet would be if the pointer pointed at the player's chest height. It is one sprite, drawn for the player that aims; it is not a ring on the ground in world space.
2. **It is shown while the player's aiming flag is on** (the button's 0.15 s gate, the key at once, a swing in progress: player-aiming AIM-A), for any hands except an aimed firearm (bare hands, bat, knife, axe measured), sneaking or not, key or button, and not otherwise (short tap, the pointer over a window that took the press: nothing). An **aimed firearm** (a pistol, revolver, rifle or shotgun in hand, measured for three) gets the **reticle** instead: four small arcs and a small circle round the pointer (AR15 to AR18), and no ring.
3. **Colour: the opposite of what is under it, at a fixed alpha.** Each pixel of the marker is the screen's pixel blended with the **inverse of the world picture's pixel** (or with white where the world's pixel is a mid grey), by the option `iso_cursor`: 0 off, then **5, 10, 15, 30, 50 (default), 75 percent** (measured 0.050, 0.100, 0.150, 0.300, 0.500, 0.750 to the third decimal). It does not pulse, fade, scale with the weapon, its range, the aim cone or the skill, and the darkness does not dim it.
4. **It is drawn last in the world and before the interface:** above characters, trees, roofs, the light, the final colour pass; under every interface window (the hotbar covers it), clipped by the window's edge.
5. **Size follows the zoom, not the weapon:** the picture is 1/zoom of its size (at zoom 0.5 it is 256 by 512 pixels, at 1.5 it is 85 by 170); the world is 1/zoom on screen too, so the marker keeps its proportion to the characters.

## Behaviour

While a local player's aiming flag reads true, the player is alive and the game is not paused, the frame gets one marker at the aim point of the pointer: for an aimed firearm the reticle, for everything else the ring picture, unless the option `iso_cursor` is 0.
The marker is made after the world has been drawn and the last colour pass has been applied, as a small picture laid over the window in screen space at the pointer's pixel, so nothing in the world (a wall between, a roof, a character, the dark of the night) hides or tints it.
The mouse's own pointer is hidden while the player aims (AR20), so the marker is the only thing that shows where the aim is.

## Inputs

- The aiming flag of the player ([player-aiming](../sim/player-aiming.md) AIM-A): the same flag as the camera's pan and the strafe (AIM-C1: one source). The marker reads it **in the frame**, not as the update before left it (source; the marker is a draw call, not part of the update).
- The pointer pair `(x, y)` of [camera](camera.md) P10 (the window pointer's y cut toward zero minus one). Measured: for the window pointer at (900, 300) the pole stood in the columns 901 and 902 and began in the row 302, which is the picture's columns 65 and 66 and row 131 placed with its top-left corner at (836, 171) = (900 - 64, 299 - 128). For a gamepad the position is the one that the stick makes (AR22).
- The zoom `Z` of the camera ([camera](camera.md) F, K9).
- The options (AR19): `iso_cursor` and `showCursorWhileAiming`; for the reticle also `reticleMode`, `showAimTexture`, `aimTextureIndex`, `showReticleTexture`, `reticleTextureIndex`, `showValidTargetReticleTexture`, `validTargetReticleTextureIndex`, `crosshairTextureIndex`, `maxCrosshairOffset`, `reticleCameraZoom`.
- Whether the item in the hands is an aimed firearm (the item script's flag `IsAimedFirearm`, data `media/scripts/generated/items/weapon.txt`: 22 firearms in the pinned build: the pistols, the revolvers, the rifles, the shotguns, the cap guns) and whether the aim input is the aiming key or button (for the keyboard the key and the precision key are one input).
- The scene picture before the last colour pass (the marker samples it; AR11) and the screen as it is after the pass (the marker is blended onto it).
- The install's pictures: `media/ui/isocursor.png` for the ring; `media/ui/Reticle/crosshair{0..2}{0..3}.png` (64 by 64), `media/ui/Reticle/targetReticle00..06.png` and `media/ui/Reticle/aimCircle00..17.png` (256 by 256) for the reticle. Loaded from the user's install at run time; never copied into the repository.

## Outputs

One picture per aiming local player per frame, laid over the window. No state: nothing is stored, nothing is saved, nothing reaches a Lua script except through the option getters (Lua-visible API).

## Rules: when the marker is shown

- **AR1 The marker is shown in every frame in which the aiming flag is true, and in no frame in which it is false.** Measured: all 26 frames with the flag true and the option on showed it (bare hands, bat, knife, axe; right button and Left Ctrl; sneaking; the pointer at 6 places; zoom 0.25 to 1.5; day and night; the six alpha steps) and the 4 frames with the flag false did not: the player not aiming with the pointer
  at the aim place (before and after a hold), a short tap of the right button (3 updates: the flag never came on, [player-aiming](../sim/player-aiming.md) AIM-A1) and the right button held over the hotbar (the interface took the press: AIM-A8). So **the right button's 0.15 s gate, the key's immediate effect and everything else that sets the flag are the marker's conditions**, and the marker has no delay or fade of its own: it is on in the frame after the flag.
- **AR2 What does not change it.** Bare hands, a baseball bat in both hands, a kitchen knife and an axe gave the same marker in the same pixels (96 of 98 pole rows over the neighbours in each, the same box); sneaking changed nothing; the right button and Left Ctrl gave the same marker (measured, `s1_rmb`, `s2_ctrl`). The strafe, the movement keys and the gait do not enter.
  A melee swing, a shove, a stomp or a grab in progress keeps the flag on (AIM-A5) and so shows the marker, whether or not the aim input is held. Measured for the shove: bare hands, **no aim input**, the melee key (Space) held: the flag read true for 41 updates (the shove animation's length), and the frame taken in it shows the ring (96 of 98 pole rows, `m_shove` of run `aimmisc`); the swing, stomp and grab are source only.
- **AR3 Not for the dead, not while paused.** No marker for a dead player and none while the game is paused. Source for the dead; the paused world is measured: Left Ctrl held (the flag true), the world paused through the speed control, the frame shows the world and **no marker** (0 of 98 pole rows; `m_paused` of run `aimmisc`).
- **AR4 The option `iso_cursor` set to 0 shows no ring.** Measured (`a0`: the flag true, the same scene as `a1` to `a6`, no pixel of the marker; and a bat at zoom 1.5, `bat_iso0` of run `aimreticle`, none). It does not stop the reticle (AR16, measured in `r_iso0`).
- **AR5 Which player.** One marker per local player (split screen: each at its own pointer or stick, inside its own screen rectangle); never for a remote player. Source only.

## Rules: where the marker is drawn

- **AR6 The place: the picture is centred on the pointer pair.** The picture's size is `w = floor(128 / Z)` by `h = floor(256 / Z)` pixels (`Z` the camera's zoom: 1 gives 128 by 256, 1.25 gives 102 by 204), its top-left corner is at `(x - floor(w / 2), y - floor(h / 2))` of the window (the pair `(x, y)` is the one the game reads: P10).
  Measured: against a frame of the same aim state with `iso_cursor` 0 (`a0`), the pixels of the texture's mask placed with the top-left corner at `(x - 64, y - 128)`, `(x, y)` the pair the game logged (the window pointer's y minus one), changed by more than 25 levels in **312 of 312** mask pixels at (900, 299) (the frames of the button, the key, sneaking, the bat and the axe: 6 frames),
  **312 of 312** at (1000, 559) and at (640, 599), 308 of 312 at (300, 199) (the other four lay on a dark detail of the scene) and 264 of 264 of the mask pixels that lie inside the window at (1275, 99); no shift of one pixel in any direction scored better. At zoom 1.25 the pole ran from row 301 to 379 (computed 197 + 131 / 1.25 = 301.8 to 197 + 228 / 1.25 = 379.4);
  at 0.75 it had 132 rows (98 / 0.75 = 131); at 0.25 the pole was 8 pixels wide and the ring 112 pixels wide (4 times the 2 and 28 of zoom 1; the marker 512 by 1024 pixels) and the pole began 12 pixels below the pointer.
- **AR7 The pointer's position is the aim point's screen position, taken per frame and not smoothed.** The marker has no memory: the position of a frame is the pair of that frame, so it moves with the mouse at once, ahead of the player's body (which turns by the animation's own step: [player-aiming](../sim/player-aiming.md) AIM-F2). It is **not** the world point the player faces:
  the facing is the world point under the same pair at the height of the chest (AIM-F4: 94.6 pixels above the feet's row), the marker is the pair itself (the pole's top is at the pair, the ring is 101 pixels below it). The ring therefore marks the ground under the aim point about 6 pixels (at zoom 1) lower than the aim origin's own foot point; it is a drawing at the pointer, not a projection of a world point.
  Source only for "per frame, no smoothing" (the marker reads the pair at the moment it is drawn; nothing in it keeps a previous value).
- **AR8 The picture does not depend on what is under it except for its colour** (AR11); it is not placed on a tile, not hidden by a wall or a roof, not cut by the see-through mask or the cutaway.
- **AR9 The window clips it.** The picture is cut at the window's edges (the viewport of the player: the window for one player). Measured: the pointer at (1275, 100) showed the pole whole and the ring cut at the right edge (columns up to 1279). The pole of a pointer near the bottom is cut at the bottom (the hotbar scene: the pole's rows to 719).

## Rules: the look

- **AR10 The shape.** The picture's mask is the texture's pixels whose alpha is above 0.1 (a hard test, not a blend: the edge has no soft fringe at zoom 1): 312 pixels in the pinned build's picture: the pole in the columns 65 and 66, rows 131 to 229; the ellipse in the rows 222 to 235 and the columns 52 to 79 (28 wide, 14 high), its outline 1 to 4 pixels thick in the mask, crossed by the pole; the whole inside the picture's 128 by 256. Data (the texture read as data) and measured (312 of 312 mask pixels brighter than the scene by the expected amount at the 6 places). At other zooms the picture is stretched and the test is applied to the stretched alpha: at 0.25 (picture 512 by 1024) the pole was 8 pixels wide with straight edges and the ring 112 by 56, so the scaling keeps the mask's shape (the filter's softness at the edge was not measured); at 1.25 and 0.75 the pole ran the full computed length as a thin line.
  An implementation that rebuilds the shape from lines must give a pole of 2 pixels at zoom 1 from 3 to 100 pixels under the pointer and an ellipse 28 by 14 centred 101 pixels under it, but the picture from the install is the exact source.
- **AR11 The colour rule.** For each pixel in the mask: let `s` be the colour of the **world picture** at that pixel of the screen (the scene before the last colour pass; [final-pass](final-pass.md)) as 0 to 1 per channel. The marker's colour is `m = 1 - s` per channel, **except that where `s` lies within 0.2 of the grey (0.5, 0.5, 0.5) in the sense of the distance of the three channels (`|s - (0.5, 0.5, 0.5)| < 0.2`) the marker's colour is white `(1, 1, 1)`**.
  The pixel on the screen is then `out = (1 - a) * screen + a * m` with `a` the alpha of AR12. The screen pixel is the one **after** the colour curve and the filter of the final pass, so the marker is not changed by that pass.
  Measured. (1) Over the character (`over_player`: the pole and ring laid over the dark shorts, the skin and the boots of the played body, 312 mask pixels; the scene pixel before the marker taken from a frame of the same pose with the marker elsewhere, the colour curve of the final pass undone with the curve's own formula, F1): the rule predicts the frame's pixels to a mean absolute error of **0.020** (0 to 1 scale), always-white to 0.099 and always-inverse to 0.039;
  273 of the 312 pixels are not near grey and are inverted (error 0.015; white would be 0.105), 39 are near grey and are white. (2) On mid-grey asphalt (the usual case): the scene's 135, 133, 125 became 195, 194, 190 at alpha 0.5, which is the halfway to white (195, 194, 190). (3) On grass (`p2`) and at night the marker's pixels read as a near neutral grey (132 on grass where the scene was 79, 90, 38; 124 at night where the scene was 89, 54, 19): the inverse blended half and half.
  The marker is therefore made from the picture before the last colour pass but blended onto the picture after it (Q-AR2). The exact place the stock samples at a zoom other than 1 (its world picture is stored at the window's size times the zoom) is **not measured**: on the grey asphalt of the test scene the pole's pixels are the halfway to white of the scene beside them at 1.25, 1.5, 0.75 and 0.25 to within 1 level (195, 194, 190 at 1.25; 190 at 0.25) and within 11 levels at 0.5 (the pole straddles two pixels there), so on a near-uniform grey the zoom does not matter; on a varied background the sampled place was not checked.
- **AR12 The alpha.** `a` is set by the option `iso_cursor` (0 to 6; default 5): **0: no marker, 1: 0.05, 2: 0.10, 3: 0.15, 4: 0.30, 5: 0.50 (the default), 6: 0.75.** Measured: the pole's pixels moved from the scene towards white by 0.050, 0.101, 0.153, 0.300, 0.500, 0.750 of the way (the three channels agree to 0.004). The option screen shows the six percentages and "Off" as `5%`, `10%`, `15%`, `30%`, `50%`, `75%`.
  The alpha is the same in every pixel of the marker, does not pulse and does not fade in or out: a marker is at its full alpha in the first frame of the flag and gone in the first frame without it (frames 12 updates after a state change were the closest measured; the source draws the marker every frame from the flag, with no timer; a fade is not in the source either).
- **AR13 Nothing scales or tints it.** The weapon's range, accuracy, the aim cone and the player's skill do not change the ring: bare hands, a bat, a knife and an axe at the same pointer made the same 96-row pole; no tint appears with a target under the marker.
  (The reticle of AR15 to AR17 is the part of the aim display that follows the chance to hit.)
- **AR14 Draw order and layer.** The marker is drawn after the world has been composed into the window, after the last colour pass (the world's final stage) and **before the interface**:
  (a) over every character, including the player's own body (measured `over_player`: the pole and ring lie over the body and feet, the colours inverted from the character's clothes);
  (b) over trees, roofs, walls and the darkness (no world draw can cover it);
  (c) **under every interface window**: Left Ctrl held with the pointer over the hotbar (the interface visible; the window pointer (640, 690)) showed the marker's pole only as a faint lift of 14 to 15 levels (of 255) on the hotbar's dark, semi-transparent panel (0.5 alpha toward white would be 100 levels, so the panel hides it almost completely): the marker is under the panel. Measured (`s4_hotbar_ctrl` against `s3_hotbar_rmb`).
  So: world, final pass, marker, then the interface layer, then the mouse's own pointer (which is hidden while aiming, AR20).

## Rules: the reticle for an aimed firearm

- **AR15 Which kind of marker.** The marker is the **reticle** instead of the ring when the aiming player has an **aimed firearm** in the hands (the item's script flag `IsAimedFirearm` and not marked as a fake weapon; for the keyboard, the aim key or button is also the precision input, so every keyboard aim with such a firearm; for a gamepad the precision trigger).
  The mode is chosen again in every update: a firearm's reticle and a melee weapon's ring are never both shown. Measured: a pistol with the right button and with Left Ctrl, a hunting rifle and a shotgun: reticle and **no ring** in all four frames (`w_handgun_rmb`, `w_handgun_ctrl`, `w_rifle_rmb`, `w_shotgun_rmb`); bat, knife and axe: the ring. A ranged weapon that is not flagged an aimed firearm gets the reticle when the combat code asks for it (source: the weapon update of the ballistics sets the reticle for any ranged weapon; not measured: none in the 22 firearms is unflagged).
- **AR16 What the reticle is made of (zoom 1, the default options).** Five pictures of 16 by 16 pixels laid on the pointer pair, each centred (top-left at `(x - 8, y - 8)`, `(x, y)` the pair): the **centre circle** (`targetReticle00`, drawn white, a ring filling its 16 by 16 tile: bright pixels in x 892 to 907 and y 291 to 306 for the pair (900, 299)) at offset (0, 0); and four **arcs** (`crosshair00` left, `crosshair01` up, `crosshair02` right, `crosshair03` down), each a 16 by 16 tile
  at the distance `d` from the centre: left `x - 8 - d`, right `x - 8 + d`, up `y - 8 - d`, down `y - 8 + d`. The arc occupies 4 pixels on the tile's inner side: the left arc is the tile's columns 0 to 3, so the left arc's bright pixels lie at `x - 8 - d + 0 .. 3`; the right arc's at columns 12 to 15 (measured: left 856 to 859 and right 940 to 943 for `d = 36`, the pair (900, 299); top rows 255 to 258 and bottom 339 to 342).
  The size of the 16 by 16 tiles is the aim picture's size / 16 (256 / 16 at index 0 for all five pictures: the arcs' own size, 64 pixels, is scaled to the aim picture's). Colour: white, **fully opaque** (alpha 1.0), blended over the screen (ordinary alpha): the option `iso_cursor` does not change it (measured `r_iso0`, `r_iso2`, `r_iso6`: the same 202 bright pixels in the same boxes as `r_iso5`; run `aimreticle`). The centre circle is drawn only with `showReticleTexture` (default on; measured: off removes it and leaves the four arcs, `r_nocross`). The aim picture (`aimCircle`, a filled disc) is drawn only with `showAimTexture` (default off); measured with it on: a filled 16 by 16 disc at the centre whose pixels are the halfway to white of the scene (195 over 135: the alpha of `iso_cursor` 5), the arcs unchanged (`r_aim`; the circle's own outline reads 225 over the disc). The valid-target picture (`targetReticle`, index 3 by default) only when the player has a valid target: not measured.
- **AR17 The arcs' distance `d` follows the chance to hit and is smoothed.** `d` goes toward its target, `5 + (m - 5) * (1 - chance / 100)` pixels, at one tenth of the way per frame (`m` is `maxCrosshairOffset` percent of the window's width, 64 pixels at the default 5 percent and 1280 pixels; the initial `d` is 60), with `chance` the player's hit chance for the weapon in hand at the pointer, 0 to 100 (reticle mode 0; mode 1 uses the aim penalty `p`: `p / 20` in place of `1 - chance / 100`).
  Measured steady `d` with no target: **36 or 37 for the pistol (36 in `w_handgun_rmb` and `w_handgun_ctrl`, 37 in the second run), 37 for the shotgun, 57 for the hunting rifle** (the three played by the same untrained character; the chance of the combat spec, which this spec does not hold, is then about 47, 46 and 12 percent). The combat spec owns the chance; the reticle takes it as an input. Source for the formula and the one tenth; measured for the three steady values.
- **AR18 Zoom.** The reticle's tiles are 16 by 16 pixels whatever the zoom, unless the option `reticleCameraZoom` (default off) is on: then they are `16 / Z` (the ring picture is always `1 / Z`). Measured at zoom 0.25 (`z05_off`, `z05_on` of run `aimreticle`, named for the zoom the script meant): with the option off the arcs and the circle are the same 16 pixel tiles in the same boxes as at zoom 1 (left arc 855 to 858, centre 892 to 907); with it on every tile is 64 by 64 (`16 / 0.25`; the bright pixels of the four arcs span 56 to 134 pixels in the boxes of the frame): the reticle grows with the picture of the world.

## Rules: the options

- **AR19 The options (client options file `options.ini`, the option screen "Display", defaults measured as read from a fresh profile).** `iso_cursor` 5 (the marker's alpha above; also the switch of the hiding of the mouse's pointer, below); `showCursorWhileAiming` false (true keeps the mouse's own pointer on the screen while aiming);
  `reticleMode` 0 (0: the arcs follow the hit chance; 1: the aim penalty); `showAimTexture` false; `aimTextureIndex` 0 (0 to 17: the picture of the aim circle and the size of the reticle's tiles); `showReticleTexture` true (the centre circle); `reticleTextureIndex` 0 (0 to 6); `showValidTargetReticleTexture` true; `validTargetReticleTextureIndex` 3 (0 to 6);
  `crosshairTextureIndex` 0 (0 to 2: which of the three sets of arcs); `maxCrosshairOffset` 5 (the widest the arcs go, in percent of the window's width; the option's stored range is 0 to 11 and a value outside it is refused, so the menu entries 100 to 20 percent change nothing; **quirk**, see Q-AR1); `reticleCameraZoom` false. All eleven are in `spec/data/client-options.tsv`.
  No sandbox variable and no server setting touches the marker; the menu's two colour entries "target colour" and "no target colour" set the reticle's tints for a valid target and for none. (Mode names and picture counts: data, the option screen's Lua.)
- **AR20 The mouse's own pointer** is hidden while the local player aims when `iso_cursor` is not 0 and `showCursorWhileAiming` is false and no interface window is under the pointer or asks for a visible pointer. Source only (the grabs of the hidden display do not show the pointer).
- **AR21 No setting of ours may name these options** ([engine-settings](../design/engine-settings.md): the stock's names are read from the stock options store, not repeated).

## Rules: controller and vehicle (source only)

- **AR22 A gamepad's marker is drawn at the position the right stick makes**: the stick (beyond 0.2 of its range, rescaled over 0.2 to 0.99 with an ease-out quadratic curve and a minimum of 0.01 / Z) places a point around the screen's centre (shifted up by the chest height); the ring or reticle is drawn there, smoothed by the aiming mode's lerp.
  Not measured (no gamepad on the hidden display). The aiming flag is the one of [player-aiming](../sim/player-aiming.md) AIM-J1.
- **AR23 In a vehicle** the flag is the aim key's (AIM-V1) and the marker follows it like any other. Not measured.

## Quirks

- **Q-AR1 The option `maxCrosshairOffset` cannot take its menu's 100 to 20 percent.** Its stored range is 0 to 11 while the menu offers 100, 90, ..., 5; the setter **refuses a value outside the range and keeps the old one**. Measured (`clamp` lines of run `aimmisc`, the option at its default 5): set 100, 50 and 20 read back 5; set 11, 10, 5 and 0 read back 11, 10, 5 and 0. So choosing 100 to 20 percent in the menu changes nothing, and only 10 and 5 percent work. Copy (a fix would make a value work here that the stock refuses). Registry: `docs/parity/fixes.md` Q311.
- **Q-AR2 The inverse samples the world picture, not the screen,** so the marker's colour is the inverse of the picture before the final colour curve and filter, blended onto the picture after them. A renderer that blends with the inverse of the screen pixel differs by the curve (0.015 mean on the measured pixels). Copy; no registry row (an implementation detail the pixels show).
- **Q-AR3 The ring is 101 pixels under the pointer, not at the aim origin's foot point** (AR7: about 6 pixels lower than the chest-height aim point's ground projection). Copy.

## Ranges and edge cases

- Zoom: the marker is `floor(128 / Z)` by `floor(256 / Z)`. At very small `Z` the picture is larger than the window and is clipped (zoom 0.25 gives 512 by 1024).
- The pointer outside the window (a button held and dragged out, P10's clip) is drawn at the clipped pair, and the picture is clipped by the window.
- Pointer on the interface: no aim with the button (AIM-A8) so no marker; with the key the marker is drawn under the window (AR14 c).
- The aim input held on the loading or pause screens: nothing is drawn (paused, AR3).
- More than one local player: one each (AR5).
- A weapon change while aiming switches ring and reticle in the next update (AR15).

## Randomness

None.

## Lua-visible API

`getCore():getIsoCursorVisibility()`, `setIsoCursorVisibility(n)`, `getOptionShowCursorWhileAiming()`, `setOptionShowCursorWhileAiming(b)`, `getOptionReticleMode()`, `setOptionReticleMode(n)`, `getOptionShowAimTexture()`, `setOptionShowAimTexture(b)`, `getOptionAimTextureIndex()`, `setOptionAimTextureIndex(n)`,
`getOptionShowReticleTexture()`, `setOptionShowReticleTexture(b)`, `getOptionReticleTextureIndex()`, `setOptionReticleTextureIndex(n)`, `getOptionShowValidTargetReticleTexture()`, `setOptionShowValidTargetReticleTexture(b)`, `getOptionValidTargetReticleTextureIndex()`, `setOptionValidTargetReticleTextureIndex(n)`,
`getOptionCrosshairTextureIndex()`, `setOptionCrosshairTextureIndex(n)`, `getOptionMaxCrosshairOffset()`, `setOptionMaxCrosshairOffset(n)`, `getOptionReticleCameraZoom()`, `setOptionReticleCameraZoom(b)`, `getTargetColor()`, `setTargetColor(c)`, `getNoTargetColor()`, `setNoTargetColor(c)` (all on the core object; used by the shipped option screen); `getCore():setFlashIsoCursor(b)` (the tutorial; no effect on the frame path measured here: **unconfirmed**).
The player's `isAiming()` is the flag (player-aiming).

## Harness

Scripts `tests/oracle/player/aiming/aim_ring.lua` (36 scenes: no aim, button, key, the six alpha steps, six pointer places, edge, over the player, night, seven zoom steps, hotbar with the button and with the key, hands: bare, bat, knife, axe, pistol, rifle, shotgun, sneaking, a tap), `aim_reticle.lua` (the reticle's options, zoom, a bat with the option 0) and `aim_ring_misc.lua` (a shove with no aim input, the option's clamp, a paused frame), checker `tests/oracle/player/aiming/check_aim_ring.py` (the pairs: a frame with the marker against the frame of the same aim state with `iso_cursor` 0).
The camera pan must be off (`panCameraWhileAiming` false), or the world moves between the frames of a pair. The scripts use `Pz.shot` of the motion mod (a frame of the running world). Run (from the repository root, behind the guard and the client lock):

```
python3 tools/oracle/resource_guard.py run --role motion --label aimring -- \
  python3 tools/oracle/client_motion.py --accept-tos --label aimring --script tests/oracle/player/aiming/aim_ring.lua --seconds 900
python3 tests/oracle/player/aiming/check_aim_ring.py .local/motion/aimring-<run> --tex .local/oracle-install/media/ui/isocursor.png
```

Our side: the implementer's task in `docs/plans/agent-queue.md` ("The aim marker") adds a window harness of the same scenes (`frames.py`-style pairs with and without the marker on our client) and the pixel test of the texture's mask.

## Coverage ledger

| Rule | Known by |
|---|---|
| AR1 shown iff the flag | M (26 frames with, 4 without: no aim twice, a tap, a hotbar press) |
| AR2 hands, sneaking, key or button, shove | M (bare, bat, knife, axe; sneaking; both inputs; a shove with no aim input) |
| AR3 dead, paused | S (dead); M (paused frame: no marker) |
| AR4 iso_cursor 0 | M (`a0`) |
| AR5 one per local player | S |
| AR6 place and size | M (6 places, 312 of 312 mask pixels; zoom 1.25 and 0.75 lengths) |
| AR7 per frame, not the world point | S for "no smoothing"; M for the offset |
| AR9 window clip | M (edge) |
| AR10 shape | D + M |
| AR11 colour rule | M (error 0.020 over 312 pixels; grass, night) + D (shader read as data) |
| AR12 alpha table | M (six steps, three channels) |
| AR13 no scale or tint | M (four hands kinds) |
| AR14 order | M (over the player; under the hotbar) |
| AR15 ring or reticle | M (pistol twice, rifle, shotgun; bat, knife, axe) |
| AR16 the reticle's parts | M (positions of the arcs and circle; the circle option; the aim disc) + D |
| AR17 the arcs' distance | M (three steady values) + S (formula, lerp) |
| AR18 reticle zoom | M (zoom 0.25, option off and on) |
| AR19 options | M (defaults read in a fresh profile, ranges in the data table) + S (effects) |
| AR20 pointer hidden | S |
| AR22, AR23 controller, vehicle | S |

M = measured with the stock client, D = shipped data, S = source only.

## Open

- The marker's colour at zoom other than 1 where the world picture is a different scale: the sampled place is not measured (AR11).
- The swing, stomp and grab (source), the dead player, the fade (none in the source) and the controller: see the coverage ledger.
- The `reticleMode` 1, the valid-target picture and the tints: source only.
- `showCursorWhileAiming` and the hidden pointer: not visible in the hidden-display grabs.
