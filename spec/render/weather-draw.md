# Weather drawing: rain, snow flakes, cloud shade, fog, wet ground and puddles, snow on the ground, lightning, and the sound parameters

Ledger ids: render.weather.pipeline.001, .precip.001, .precip.wind.001, .precip.zoom.001, .cloud.001, .fog.001, .fog.quality.001, .mask.001, .snowground.001, .puddles.001, .lightning.001, .final.001, .options.001,
audio.weather.params.001, audio.weather.ambient.001, audio.weather.thunder.001 (`spec/ledger/weather.tsv`); answers `render.cutout.weather.001` (extends cutout-audit CO-X3), `camera.cull.weather.001` (extends camera K8),
`audio.cat.weather.001` and `audio.cat.ambient.001` for the weather part (QUESTIONS).          Tier: exact for the numbers of the layers and the fog rectangles, statistical for where a streak or flake is.
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)
Provenance: `spec/PROVENANCE.md`, entry "spec/render/weather-draw.md". Companions: [weather](../time/weather.md) (what the numbers are), [lighting-sky](lighting-sky.md) (how the climate becomes the sky light, the lightning flash LS7), [final-pass](final-pass.md)
(the picture-level shader), [lighting](lighting.md) Li14 (the first weather pictures), [camera](camera.md) K8 and P9 (tiling and pan), [cutout-audit](cutout-audit.md) CO-X3, [erosion](erosion.md) (snow sprites of plants and roofs).
Written by a spec writer who measured first (the screens oracle, runs `lt-e6` of 2026-11-08 and `wx-1` of 2026-11-15) and then read the decompiled source (class E) for the form. Marks as in weather.md: **M** measured, **D** derived (the rule is the
model that equals the pictures), **S** source only (extra review). The numbers of the shipped shaders and textures are class A data: the engine reads them from the install, this file says what is fed to them.

## Behaviour

The weather reaches the picture in six independent ways. (1) **Precipitation and cloud** are particle layers: a tile of 1,024 rain streaks or snow flakes (and one of 16 cloud sprites) repeats over the whole picture in step with the world and is drawn
over everything the world drew, before the interface; it is dimmed when the player is indoors and **cut out of the player's own building** by a mask (WD8). (2) **Fog** is a veil drawn per row of the isometric floor, thicker with
distance from the player, in the colour of the fog channel; an older single-ellipse veil is used at the lowest fog quality. (3) **Wet ground and puddles** are a shader pass over the floors (heights from a texture, the sky's reflection). (4) **Snow on
the ground** is a layer of snow tiles on outdoor floors, chosen by a noise field and a target share, only in winter (or forced). (5) **Lightning** is a short flash of the sky light (lighting-sky LS7). (6) The **picture** as a whole is moved toward grey by the
climate's desaturation and tinted by the global light colour (final-pass; weather WP10, WP15, WP18). The weather also changes the sound: global parameters and one-shots (part 7, for the audio pass).

## Inputs

The final values of the climate channels (precipitation, cloud, wind intensity, wind angle intensity, fog, the snow flag, the temperature through weather WP11) as the client holds them, the gust `windTickFinal` (weather WP17c), the snow target of the cell and the winter flag
(weather WP19), the three puddle values (weather WP20), the player's square (indoors or not, its building, the room regions), the camera (zoom, offsets, pan), the game's multiplier of the update (`delta`), and the client options below.

| Option (client `options.ini` / sandbox) | Default | Effect |
|---|---|---|
| `fogQuality` (0 to 2, file only) | 0 | 0 and 1: the row fog (WD7), 0 with six octaves and two layers, 1 with three octaves and every second row; 2: the old ellipse (WD7b) and the old fog particle layer; also the climate rescale (weather WP15, WP18) |
| `renderPrecipitation` (1 to 3) | 1 | 1: precipitation drawn through the player's mask (indoors cut out); 2: precipitation drawn without the mask (also indoors); 3: not drawn |
| `renderPrecipIndoors` | true | **no reader** (dead) |
| `precipitationSpeedMultiplier` (0.01 to 1 or more) | 1 | multiplies the speed of rain streaks and snow flakes |
| `puddles` / `perfPuddles` (0 to 3) | 0 | 3: no puddles at all (the shader is not built); the quality (0 high, 1 medium, 2 low) picks the shader; at 0 puddles also lie on upper floors indoors |
| sandbox `MaxFogIntensity` (1 to 4) | 1 | the **drawn** fog is capped at 1, 0.75, 0.5, 0 (weather SB-W8) |
| sandbox `MaxRainFxIntensity` (1 to 3) | 1 | the drawn precipitation is times 1, 0.75, 0.5, then `0.05 + 0.95 x` when above 0 |
| sandbox `EnableSnowOnGround` | true | the snow target is not applied when false (S) |
| debug options `Weather.Fog`, `Weather.Fx`, `Weather.Snow`, `Weather.WaterPuddles` (debug mode only) | on | each pass can be switched off |

## Rules

### Part 1. From the climate to the layers

- **WD1 The intensity pipeline (S for the steps, M for the particle counts).** Each update, with `delta` the multiplier of the update (the client's `getMultiplier()`: the speed's factor times the frame-time factor times 0.8), the client's weather layer takes the final channel
  values as *targets* and moves its own values toward them by a fixed step per update, times `delta`: precipitation, cloud, fog, wind intensity, wind angle intensity by 0.005, the wind used for streaks (`windTickFinal` squared, WD6) by 0.025, the share of rain and of snow by 0.005 (the
  precipitation target goes to the rain share when the snow flag is false, else to the snow share; the other share goes to 0), the wind-angle factor of the streak slant by 0.005 (target 0.6 for rain, 0.3 for snow), the indoors factor by 0.05. So a
  rain of 1.0 reaches full strength 200 updates after it starts. Targets are first **capped**: the precipitation `p` by the options (`p x 0.75` or `p x 0.5` for `MaxRainFxIntensity` 2 and 3) and then, **when it is above 0, mapped to `0.05 + 0.95 p`**; the fog by the cap of the
  option. The wind angle intensity goes in as it is. This is the number `getWeatherFX():getPrecipitationIntensity()` reads (`IsoWeatherFX`: `getFogIntensity`, `getCloudIntensity`, `getWindIntensity`, `getPrecipitationIsSnow`, `getRenderWindAngleRain`).
- **WD2 The layers (M for rain count and size; S for the rest).** Four rectangles of particles, each tiled over the picture:

  | Layer | Rectangle | Particles | Size | Speed (px per update) | Alpha | Fade by |
  |---|---|---|---|---|---|---|
  | clouds | 8,192 x 4,096 | 16 of the 6 textures `clouds_0..5`, ground at random | texture x 8 | `U(0.01, 0.1) x windSpeedFog` | `U(0.25, 0.75) x cloud x 0.3` | the cloud intensity and the indoors factor |
  | old fog (quality 2 only) | 2,048 x 1,024 | 16 of `fog_0..5` | texture x 2 | `U(0.01, 0.1) x windSpeedFog` | `U(0.05, 0.25) x fog` | the fog intensity and the indoors factor |
  | snow | 512 x 512 | 1,024 of `snow_1..3` | the texture, times `1 + zoomMod` | `U(1, 2) x windSpeed` (only after the first 80 updates of a life) | `U(0.25, 0.6) x (1 - 0.2 wind) x 0.7` | the snow share (WD3) |
  | rain | 512 x 512 | 1,024 | 1 pixel wide, `5 + floor(7 U)` (5 to 11) pixels long, times `1 + 2 zoomMod` | `(7 + floor(5 U)) x (1 + 0.1 windSpeed)` | `U(0.5, 0.8) x (1 - 0.2 wind) x 0.55`, halved when the player is indoors | the rain share (WD3) |

  `windSpeed = max(1, 6 x windPrecip)` and `windSpeedFog = max(1, 6 wind (4 + 16 |wind angle intensity|))` (recomputed every 16 updates). Rain colour per streak: red `U(0.75, 0.8)`, green `U(0.85, 0.9)`, blue `U(0.95, 1)`. The particle positions are random at the start and wrap
  inside their rectangle. A streak lives 20 to 59 updates, then reappears at a random place and fades in by 0.035 per update; a flake lives `80 + U(60, 500)` updates and fades in by 0.05 per update over its last 80. The speed is times `delta` and times the option
  `precipitationSpeedMultiplier`. *Measured* (run `wx-1`, scene `r_wx_pre`, lighting off, wind 0, the picture of the phase minus the clear picture of the same scene, the tip text of the loading screen at the top left left out): the pixels lighter by more than 10 grey levels are 5,796, 11,487, 15,749 and 20,757 at the precipitation 0.25, 0.5, 0.75, 1.0, which is
  20,200, 21,900, 20,700 and 20,757 per unit of the mapped intensity `0.05 + 0.95 p` (within 8 percent of a line); the number of separate streaks (8-connected shapes of at least 4 pixels) is 615, 1,195, 1,550 and 2,010, and the median shape has 8 pixels; the earlier run `lt-e6` gave 10,506, 18,806, 26,169 and 35,145 pixels changed by more than 12 in
  either direction (lighting on), i.e. 36,500 down to 34,300 per unit: the number of streaks is linear in the mapped intensity. Rain is drawn over the whole picture, including the inside of a house seen from outside (WD8). A wind of 0.5 or 1.0 with a wind angle of 0 changes nothing but the alpha factor `1 - 0.2 wind` (lighter pixels 20,432, 18,906 and 19,465 at a wind of 0, 0.5, 1.0).
- **WD3 How many particles are shown (M for the linear count, D for the formula).** A layer shows its first `floor(1,024 x share x mod)` particles (clouds and the old fog: all 16 when the intensity is above 0, none else), with `share` the rain or snow share of WD1 and `mod = 1 - (zoom - 0.5) x 0.5 x 0.75`
  (1 at zoom 0.5, 0.8125 at 1, 0.4375 at 2): at zoom 1 up to 832 streaks per 512 x 512 tile, about 2,900 on a 1,280 x 720 picture. A particle that is turned off fades out by 0.1 per update, one that is turned on fades in by 0.1.
- **WD4 Where the layers are drawn (S).** The layers repeat over the picture with the grid origin at `-(camera offset mod rectangle size)` (camera K8: `ceil(w / size) + 2` cells), so rain and snow stay fixed to the world's picture when the camera pans (and move with the pan). They are
  drawn after the floors, objects and the vision polygon of the frame (so over objects and characters), inside the world's picture before the final pass, and they are skipped for a player below ground level (camera character below level 0). With the mask (WD8) they are drawn into
  an own layer first and subtracted by the mask; without it (precipitation option 2, or a player outdoors without any mask to draw) straight over the picture.
- **WD5 Zoom (M {wx-1 phases rain080_z2, rain080_z05, snow080_z2}; the factors S).** `zoomMod = clamp((zoom - 1) x 2/3, 0, 1)` (0 at zoom 1 or below, when the zoom is enabled); a flake is `1 + zoomMod` times as large, a streak `1 + 2 zoomMod` times as long; the count follows WD3's `mod`.
  The layers are drawn in the *offscreen* picture, whose size is the screen's times the zoom (2,560 x 1,440 at zoom 2), and that picture is scaled to the screen, so on the screen a streak is `1 / zoom` of its drawn size. *Measured* (run `wx-2`, scene `r_wx_zoom`, each picture against the clear picture of the same zoom, rain 0.8, wind 0): the median extent of a streak shape on the screen is **16 pixels at zoom 0.5, 8 at 1, 9 at 1.5, 10 at 2, 8 at 2.5**
  (the formula: `8 x (1 + 2 zoomMod) / zoom` = 16, 8, 8.9, 9.3, 9.6); the pixels lighter by more than 10 grey levels are 21,384, 16,878, 23,815, 22,616 and 17,214 at those zooms (streak shapes: 595, 1,899, 2,035, 1,820, 1,624: the streaks get fainter and merge as they shrink); snow flakes: 40,649, 34,410 (zoom 1), 42,552, 46,250 and 40,151 pixels, the median flake shape 61 pixels at zoom 0.5 (a flake is drawn larger than the zoom-1 dot and the picture is
  magnified) and 10 to 13 at 1.5 to 2.5. The factors of WD3 and WD5 are therefore confirmed in direction and size for the streak length; the counts per screen are `tiles on the offscreen x floor(1,024 x share x mod)` (720, 2,340, 4,050, 5,040 and 4,490 streaks on the offscreen for zooms 0.5, 1, 1.5, 2, 2.5 at rain 0.8), of which the screen shows all, faint.
- **WD6 Slant and wind (M {phases rain080_ap, rain080_an, rain080_w0, rain080_w100}; D for the formula).** The streak direction is an angle `phi` measured from the right-hand axis down toward the bottom of the screen: 90 is straight down. `windPrecip` is the layer's wind value of WD1
  (the squared gust). The angle of the layer: if the wind angle intensity is above 0, `phi = lerp(windPrecip, 90, 54 g)`; if below 0, `phi = lerp(|windPrecip|, 90, 180 - 54 g)`; if exactly 0, 90 (`g` the stepped factor: 0.6 for rain, 0.3 for snow). A particle's own direction is
  `phi + offset (1 - 0.5 windPrecip)` with `offset` a random +-3 degrees (rain) or +-15 (snow). **Only the sign of the wind angle intensity matters** (not its size). So rain at full gust slants 57.6 degrees (toward the right for a positive intensity, the left for a negative one), snow 24.3 degrees. The
  streak's long side points along its motion.
  *Measured* (run `wx-1`; the angle of the long axis of each streak shape from the vertical, median over about 1,400 streaks; the measuring method recovers synthetic lines to within 2 degrees): rain 0.8 with a wind of 0.6: wind angle intensity +1: **+22.5 degrees** (quartiles 19.9 and 25.7), -1: **-20.8** (-22.7, -19.2), +0.5: +18.0 (14.7, 19.2); wind angle 0 at a wind of 0, 0.5 and 1.0: median -5 to -6 with quartiles of
  about +-11 (the spread of short digital shapes; the true streak is within 3 degrees of the vertical). At a gust `windTickFinal` near 0.6 the formula gives `57.6 x 0.36 = 21` degrees: equal within the gust's own movement (the gust is a slow noise of +-0.1, so the slant of a phase varies by about 5 degrees). The snow flakes are soft dots of 3 to 5 pixels: no slant is measurable.

### Part 2. Clouds

- **WD7a The cloud layer (S for the layer, M for the picture, lighting Li14).** The cloud sprites (WD2) are drawn with a blend that darkens: with the cloud channel at 1 the picture's mean is multiplied by 0.80 (lighting Li14: 0.949, 0.900, 0.851, 0.803 at 0.25, 0.5, 0.75, 1.0) in an uneven pattern (a drifting shade), by the
  alpha `U(0.25, 0.75) x cloud x 0.3` of each sprite. They move with the wind angle of the clouds `lerp`: intensity above 0: below 0.5, `lerp(2 x, 90, 0)`, above, `lerp(2 (x - 0.5), 360, 270)`; below 0: `lerp(|x|, 90, 270)`; speed WD2. Clouds are drawn at every cloud intensity
  above 0 and are masked like rain (WD8).

### Part 3. Fog

- **WD7 The row fog (qualities 0 and 1; M for the picture, D for the geometry, the shipped `fog.frag` is the per-pixel function).** Fog is drawn for the floor levels 0 and 1 only (level 1 with half the alpha, `secondLayerAlpha` 0.5; quality 1: 1.0), only when the fog intensity `f` is above 0, never for a player in a room on level 1 or above,
  and not at all when `fogQuality` is 2 or the debug option is off. The fog value is the climate's, stepped 0.005 per update toward the target (WD1). For each diagonal row of squares `x + y = const` that crosses the picture (rows in the order of the isometric painter) the squares of
  the level that are **outdoors and not in a room** (squares that do not exist yet count as outdoors) are grouped in unbroken runs; every run is a rectangle on the screen from the screen x of its first square minus 64 pixels to the screen x of its last square plus 64, from the first square's screen y minus 160 to that plus 32
  (192 pixels high). The rectangle is drawn with the noise texture `fog_noise.png` (u from `(startX mod 6) / 6` across `(width / 128) / 6`), alpha `f` times the layer factor, blend (source alpha, one minus source alpha), under the depth rule of the row (so a nearer object draws over the
  fog of the rows behind it and the fog of nearer rows draws over farther objects). Quality 0 draws every row, quality 1 every second row. The shader gets (per picture): the offscreen size and zoom, the noise octaves (6 at quality 0, 3 at 1), the alpha `f`, the world offset and the right-click (pan) offset,
  the accumulated drift `(scalingX, scalingY)`, the colour of the **new fog channel** (weather WP18: `(0.9, 0.9, 0.95)` clear, tinted in storms), the border heights (`topAlphaHeight` 0.38 and `bottomAlphaHeight` 0.24 at quality 0; 0.32 and 0.32 at 1), the **clear ellipse** around the player
  (`alphaCircleAlpha`, `alphaCircleRad`: 0.1 and 2.5 outdoors at quality 0, 0.16 and 3.0 at quality 1; in a vehicle 0 and 2.0 or 2.6; in a room 0 and 1.25 or 1.5; times 0.6 on the radius in a storm), and per row an offset `offsets[|row| mod 30]` from a fixed table of thirty values between 0 and 0.9. The drift advances by
  `(cos r, sin r) x wind x delta` per update with `r = pi - (windAngleRadians - 3 pi / 4)` (not at all when the fog is 0): with **no wind the pattern is fixed** and a picture is comparable to the pixel. The ellipse is `a0 + (1 - a0) x smoothstep(0.01, 0.99, d x rad x zoom)` with `d` the distance of the pixel from the screen centre (shifted by the pan) in
  *normalised* screen units (x over the width, y over the height), `a0` = `alphaCircleAlpha`: an ellipse wider than high. The pixel's fog alpha is `max(0, (n - 0.5) / 0.5) x f x layer x ellipse x border` with `n` the noise of the six (three) octaves of the texture channels and `border` the irregular fade at the top, bottom and sides of the rectangle.
  *Measured* (run `wx-1`, scene `r_wx_pre`, clock held, wind 0, lighting off, 1,280 x 720, the player's square at the screen centre): the fog pictures at `f` = 0.25, 0.5, 0.75, 1.0 against the clear picture, the effective alpha of the veil by the distance `d` of
  the pixel from the screen centre (normalised units as above), found by regressing the fogged picture on the clear picture in each ring (alpha = 1 - slope; the top-left tip text of the picture is left out):

  | ring of d | 0 to 0.06 | 0.06 to 0.12 | 0.12 to 0.18 | 0.18 to 0.24 | 0.24 to 0.42 (a plateau) | 0.42 to 0.54 | 0.54 to 0.66 | 0.66 to 0.72 (corners) |
  |---|---|---|---|---|---|---|---|---|
  | f = 0.25 | 0.12 | 0.14 | 0.32 | 0.58 | 0.51 to 0.54 | 0.52 | 0.51 | 0.43 |
  | f = 0.5 | 0.20 | 0.27 | 0.49 | 0.75 | 0.72 | 0.72 | 0.69 | 0.55 |
  | f = 0.75 | 0.29 | 0.37 | 0.62 | 0.85 | 0.83 to 0.84 | 0.82 | 0.79 | 0.61 |
  | f = 1.0 | 0.36 | 0.46 | 0.71 | 0.90 | 0.88 to 0.89 | 0.88 | 0.85 | 0.66 |

  (the earlier run `lt-e6`, with the game's own wind, gave the same centre values 0.10, 0.19, 0.27, 0.35 and plateaus 0.53 to 0.58, 0.76 to 0.84, 0.88 to 0.94, 0.93 to 0.99: the plateau is pattern-dependent by about 0.05 when the drift differs). The fog colour read from the intercepts is 160 to 228 of 255 by ring and
  about 195 on average, a pale grey with a blue lean, after the final pass. The alpha is far above `f` because up to 12 overlapping row rectangles stack on one pixel (`1 - (1 - a)^k`): at `f` = 1 a pixel far from the player keeps 0.12 of itself, at 0.5 keeps 0.28, at 0.25 keeps 0.48. With a wind of 1.0 the pattern drifts and the profile
  moves by up to 0.05. (Li14, with the game's own wind, kept 0.53, 0.29, 0.16, 0.10 at f = 0.25 to 1.0 far from the player.)
  *Gate for task W6:* a picture of ours at wind 0 within a tolerance of the stock's `r_wx_pre` phases `fog025` to `fog100` (to be set from our own first run), and the ring table above within 0.05.
- **WD7b The ellipse veil (quality 2; S).** At quality 2 fog is drawn as one picture-sized overlay after the particles: alpha `0.8 x f x indoorsFactor` (`indoorsFactor` 0.05 per update toward 0 in a building, 1 outdoors); a textured ellipse (`fogcircle_tex`) of width `(2,048 - int(512 f)) / zoom` and height
  `(1,024 - int(256 f)) / zoom` centred on the screen centre shifted by `-pan / zoom` (nearest-neighbour filter), the four rectangles of the white texture around it up to the picture's edges, all with the fog colour `(1, 1, 1)` and the alpha; plus the old fog particle layer (WD2). It passes through the player's mask only at this quality (WD8).
  The quality also changes the climate (weather WP15, WP18).
- **WD7c Fog and the rest of the picture (M for the view distance, S for the others).** Fog shortens the *seen* distance (weather WP16: `min 3 (19 - 8 f)` to `max 3 (23 - 8 f + 7 d (1 - f))` squares); it does not change the vision cone or the light of the squares (lighting-sky LS10); it lowers the distance at which markers fade (S: world markers get
  `alpha + (1 - alpha) 2 f`). The climate's own desaturation raise and humidity rise on a fog day are weather WP15; the picture-level desaturation is final-pass.

### Part 4. The indoors mask

- **WD8 Where precipitation, clouds and (at quality 2) fog are not drawn (M {phases of r_wx_mask}; S for the build).** A player outdoors (the player's square has the exterior flag, is not in a building, and its room region is not a *fog-mask* region) has **no mask**: the layers cover the whole picture, including
  the insides of buildings seen from outside (rain falls on a living room whose wall is cut away). A player in a building, or in a connected region of rooms that is marked as a fog-mask region, gets a mask: the layers are drawn into an own picture and the mask, drawn from the squares around the building, is subtracted, so that
  **nothing is drawn over the footprint of the player's own building**: for each visible square of the player's level that is "in the building" (the same building as the player, or a square of the player's connected fog-mask regions; a square without a floor counts when some square below it in the column is of the building before any
  exterior one), the mask paints the floor diamond; at squares on the building's boundary (a neighbour to the north, west or north-west that is outside) it also paints the wall pieces and, for a door that is cut and open, the open door, so precipitation shows where a wall is cut or a door open to the player; outside squares next to the building's edge add a
  flag so the mask does not eat the world just beyond the wall. The mask is rebuilt when the player's square changes or the view's bounds do. The rest of the screen shows the layers normally. Rain streaks are halved in alpha when the player is indoors (WD2). Without a mask to draw but indoors (S: a player in a vehicle) the whole layer
  fades to 0 by 0.05 per update and back by 0.05 outdoors. Precipitation option 2 skips the mask, option 3 the layers. The fog layer of quality 0 and 1 is not masked: it simply is not drawn on squares in rooms (WD7), and not for a player in a room above ground.
  *Measured* (run `wx-1`, scene `r_wx_mask`, the player inside the house at (10697, 9383) and outside at (10704, 9383); the building of the player is the 8 by 9 squares at (10692, 9378); regions in picture pixels: the floor diamond of the building plus the same swept up 96 pixels for the walls; the difference of each picture from the clear picture of the same place):
  rain 1.0 lighter pixels per thousand: player inside: **2.3 in the building's region against 12.6 outside it** (rain is absent over the building; the picture of the difference shows the empty region following the building's diamond edges and its raised walls, and the rain starting again at the edge of the grass); player outside: 21.9 in the same region against 24.8 outside (no mask: rain over the building too).
  Snow 1.0: inside 7.7 against 39.7; outside 38.5 against 45.8. Fog 0.75: the mean of the picture as a share of the clear picture: player inside 1.04 in the building against 1.52 outside; player outside 1.59 against 2.45 (the fog is not drawn on room squares, WD7, but its rectangles from the squares around still reach over the walls). Cloud 1.0: player inside 0.97 in the building against 0.76 outside; player outside 0.81 against 0.69 (clouds are masked like rain,
  and unmasked for a player outdoors). A second picture of the rain from inside after the others (`in_rain100_again`) gave the same 2.2 per thousand: the mask is stable.

### Part 5. The ground

- **WD9 Wet ground and puddles (M {phases of r_wx_pud}; the shader is class A).** The pass runs when the shader is built (`puddles`/`perfPuddles` below 3 and shaders on), the debug option is on and wet ground or puddle size is above 0. For each floor square of level 0 (and of upper levels indoors only at `perfPuddles` 0) it draws the square's diamond with the
  shader `puddles_hq/mq/lq` (by quality), from the texture `puddles_hm.png` (a height map, 12-bit per pixel in four channels read per square), the sky box texture (the reflection: the current and the previous sky picture, blended by a shift value of the sky picture), and the ground texture below, with the uniforms: the wind-driven ripple offset
  (accumulating `(sin(6 a), cos(6 a)) x wind x 0.05` each update, `a` the corrected wind angle intensity), **muddy puddles**, **wet ground**, the wind intensity, **puddle size**, the level, and **twice the rain intensity**. Puddles are drawn after the floors and before objects and the rain splashes of the chunk, and the pass replaces the older drawing when the ground carries snow
  (when any snow target is above 0 the puddle pass is skipped for the levels where snow is drawn).
  *Measured* (run `wx-1`, scene `r_wx_pud`, a paved road and grass with a fence, lighting off, 1,280 x 720; mean over the picture, dry picture mean colour (114, 113, 70), luminance 108.5): wet ground 0.5: the red and green channels fall by 6.4 percent (mean luminance ratio 0.940), 1.0: by 12.9 percent (**0.881**, red 99.3, green 98.7, blue 69.6 unchanged), so the wet ground multiplies red and green by `1 - 0.129 x wet` and leaves blue, on
  grass and paving alike; puddle size 0.35 with wet 1.0: no puddle shows (0.883, 5,369 lighter pixels); **puddle size 0.7: puddles show** (ratio 0.965: the blobs are lighter, with a blue lean: blue 83 against 70; on paving they are pale grey patches with a darker outline, on grass darker green patches with a pale rim); puddle size 1.0: more of them (0.979);
  puddles show also at wet ground 0 (size 0.7, ratio 0.972: the pass runs when either value is above 0); muddy puddles 1.0 with size 0.7: browner and darker (0.860; red 100.9, green 93.6, blue 72.4). The blob outlines are the height texture's contours at a threshold that moves with the puddle size: none at 0.35 and many at 0.7 (the threshold lies between; not measured finer).
- **WD10 Snow on the ground (M {phases of r_wx_snow, 70 squares of the grid against the model}; D for the noise).** The ground carries snow when the cell's *snow target* is above 0 (weather WP19: `int(100 x snowFracNow)`) **and** the season is winter or snow is forced (`Core:setForceSnow`; the endless-snow cycles). Outside winter the snow
  tiles are not drawn even with a target above 0 (a thaw leaves the target for days: the ground is bare, S, and the plants' winter sprites follow the erosion's own switch, weather WP19). Each exterior square without a room, with a solid floor and not water, **in a chunk level** gets a full snow tile when the
  *snow noise* at the square is at most `target / 100`, where the noise is the layered noise of `model_snow_ground.py` (three layers of the permutation noise of the erosion: seeds 16, 32, 64, frequencies 0.5, 2, 5, weights 3, 5, 8; the argument `(x mod 256) / 10` and `(y mod 256) / 10`; the value `sum(weight x layer) / 18 / 255`), shares of full tiles by target (model, 100 x 100 squares):
  0.4 percent at 15, 8 at 30, 53 at 50, 92 at 70, 99.7 at 85, 100 at 100. A level-0 square next to water gets none. A square without a full tile is given an **edge tile** from its four neighbours' state: one snow neighbour a strip, two (opposite) a double strip, two (adjacent) an edge, three a cove, four an enclosed tile (the 48 tiles `e_newsnow_ground_1_n`, three
  variants each picked by the square's position), so the snow patches have soft borders. The snow tiles take the floor's vertex colours (`LD7`). A snow-covered roof reads the ambient times 1.2, held at 1 (lighting-draw LD6). The snow layer is drawn on the floor before the objects. The tile choice is a function of the world position and the target only, so it is the same on every machine.
  *Measured, exact* (the stock client's own solo world, probe `w3s_snow_solo.lua`, run `w3s-20261115T092027Z-48f122`: the winter ground forced, the target set every tick, the game's own answer `getCell():gridSquareIsSnow(x, y, 0)` read for a box of 41 x 41 squares on an open field after 240 frames at each target): the game answered "snow" for 891 squares at the target 100 (the *snowable* squares: exterior, no room, solid floor, no water) and for
  **890, 846, 447, 83, 9 and 0 of them at the targets 85, 70, 50, 30, 15 and 0, and the rule "a full tile where the layered noise is at most target / 100" selects exactly those squares: 5,346 of 5,346 classifications (891 squares x 6 targets) equal, no square in either set alone.** The model alone, over all 1,681 squares of the box, selects 1,679, 1,605, 969, 159, 17, 0 at those targets (the rest of the box is not snowable). The strength of the pattern is therefore exact, not statistical.
  *Measured* (run `wx-3`, scene `r_wx_snow`, the east side of a house on grass, clock held, lighting off, the winter ground forced and the target set by the mod every client tick because the climate's own update writes its own target at every update: with the target set only once the picture stayed bare in run `wx-1`): in a box of 29 x 29 squares round the player 120 squares could be classified as snow or grass from their centre pixels; at the target 100 **101 were snow and 19 never carried snow**
  (squares under the house, its porch and the roof's eave: no exterior floor); on the 101 snowable squares the model of `model_snow_ground.py` (a full tile where the noise is at most the target) agrees with the picture in **375 of 387 classifications over the targets 15, 30, 50, 70 and 85** (96.9 percent; 55 of 58, 60 of 62, 68 of 70, 91 of 96, 101 of 101), the 12 differences being squares predicted bare whose centre is white: squares with snowy neighbours,
  which carry a strip, cove or enclosed *edge tile* (WD10), so the full-tile rule and the edge rule together reproduce the picture. At the target 0 the ground is bare. The picture at 50 shows white patches with soft, irregular borders (about half the snowable squares), the grass between.
- **WD11 Lightning (M, lighting-sky LS7).** A flash is not a sprite: it is the 20 + 80 k tick fade of the sky light's ambient, daylight, desaturation and colour toward white; nothing else is drawn. The squares follow after about 9 updates.

### Part 6. What the draw needs from the sim

- **WD12** The draw reads, per frame, from the climate the channels listed in Inputs, from the sim the snow target and the three puddle values (no other weather state), and from the player and camera the position facts. Our renderer already reads the climate numbers it needs for the sky light; the new reads are the snow flag, the wind angle intensity, the gust,
  the fog colour channel, the cloud, precipitation and fog values and the puddle and snow numbers. Nothing is drawn on a dedicated server (weather FX and the thunder sound are skipped there).

### Part 7. Sound (for the audio pass; source only, trace not taken)

- **WD13 Global parameters (S).** The sound system takes eight global parameters from the climate every update: `RainIntensity` (the rain intensity, snow counts 0), `SnowIntensity` (the snow intensity), `FogIntensity` (the fog), `WindIntensity` (the wind intensity cut to three decimals), `Storm` (0, or 1 while a thunderstorm stage runs, 2 for a tropical storm, 3 for a blizzard),
  `Temperature` (cut to two decimals), `Season` (0 spring, 1 summer, 2 autumn, 3 winter; the season of the current day), `TimeOfDay` (0 from `dawn - 1` to `dawn + 1`, 1 to `dawn + 2`, 2 to `dusk - 2`, 3 to `dusk - 1`, 4 to `dusk + 1`, else 5; the date's dawn and dusk). The foley event's `RainIntensity` parameter is the same value.
  (`audio.cat.weather.001`: the parameter names and their effect on the events are in `spec/audio/banks-and-events.md`; the values here are what the game feeds.)
- **WD14 Ambience (S).** The looping ambience events are volumes: night events times the night strength, day events times `1 - night`, indoor events 0.8 indoors (else 0), outdoor events 0.8 outdoors (0.15 indoors), **rain events 1 while it rains, else 0**, with the event parameter `RainIntensity` set to the precipitation each update. Rain is "precipitation above 0 and not snow".
- **WD15 Thunder (S; weather WP21).** A strike within 10,000 units of a player starts a thunder one-shot `d / 300` seconds later (distance `d` in map units) at the strike's position, 100 high (strike) or 200 high (rumble), through the sound `Thunder` or `RumbleThunder`'s random clip, only at game speed 1 and only
  once per kind per update at speed above 1 (never then); the event has the parameters `ThunderDistance`, `Inside`, `CameraZoom`, `CharacterElevation` (categories.md). {a call trace of a storm is the open item audio.weather.trace.001}

## Ranges and edge cases

Rain at the very start of a phase is faded in (WD1): a picture is not comparable before about 200 updates. A level above 1 gets no fog (WD7). Snow on the ground of a level above 0: the snow grid exists per chunk level; indoors there is none (exterior squares only). A player on
a stair or at a door counts as in the building when the square has no exterior flag. Two local players each have an own mask and own layers (split screen: not built). The layers run on a client only. The first lightning strike of a client flashes nothing (lighting-sky LS-Q1).

## Randomness

The position of each streak and flake, its colour, size and life are drawn when the client starts (the weather layer is made once) and again at each respawn; they do not depend on the world. Statistical parity: the counts (WD3) and the pictures' statistics (changed pixels, slant), never the pattern. The fog, the snow tiles and the puddle heights are
functions of the world and camera only (no randomness) when the wind is 0. The cloud sprites' textures are drawn at the start.

## Lua-visible API

`getWorld():getCell():getWeatherFX()` (`IsoWeatherFX`: `getPrecipitationIntensity`, `getFogIntensity`, `getCloudIntensity`, `getWindIntensity`, `getWindPrecipIntensity`, `getWindAngleIntensity`, `getPrecipitationIsSnow`, `getRenderWindAngleRain`, `hasCloudsToRender`, `hasFogToRender`, `hasPrecipitationToRender`, `setDebugBounds`, the setters),
`IsoCell:getSnowTarget`, `setSnowTarget`, `gridSquareIsSnow(x, y, z)`, `RenderSnow`, `Core:setForceSnow/isForceSnow`, `getOptionRenderPrecipitation`, `setOptionRenderPrecipitation`, `getOptionPrecipitationSpeedMultiplier`, `setRenderPrecipIndoors/isRenderPrecipIndoors`, `getPerfPuddles/setPerfPuddles`, `IsoPuddles.getInstance()` (weather WP20),
`ClimateManager:getColorNewFog`, `getFogIntensity`, `getCloudIntensity`, `getWindAngleRadians`, `getWindTickFinal`, `getGameTime():getViewDist/Min/Max`, `getWorldMarkers`.

## Harness

`python3 tools/oracle/screens.py --accept-tos --run-id wx-1 --sandbox DayLength=27 --scene r_wx_pre --scene r_wx_mask --scene r_wx_snow --scene r_wx_pud` (scenes of `tools/oracle/screen_scenes/make_weather_scenes.py`; the screens mod directives `pbool`, `psnow`, `ppud` added 2026-11-15), analysis `python3 tests/oracle/weather/analyze_wx.py wx-1 [pre|mask|snow|pud] --out DIR`;
the snow squares against `model_snow_ground.py`. Gates for ours: the rain and snow counts of WD2/WD3 within 5 percent, the slant within 3 degrees, fog pictures at wind 0 within a tolerance of the stock's (W6), the snow squares equal, the mask footprints equal, puddle coverage within the measured band.
