# Lighting and darkness

**DRAFT 2026-11-05, still being extended** (first pass 2026-11-03: Li1 to Li7; second pass 2026-11-05: Li8 on; open points are listed in "Open" below; working notes in
`tests/oracle/render/LIGHTING_NOTES.md`).

Ledger ids: render.lighting.square.001, render.lighting.fullbright.001, render.light.switch.001, render.lighting.ground.001, render.lighting.source.001, render.lighting.colour.001,
render.lighting.object.001, render.lighting.season.001, render.lighting.weather.001, render.lighting.room.001, render.lighting.torch.001, render.lighting.timeofday.001,
render.lighting.darkness.001, render.lighting.generator.001, render.lighting.vehicle.001, render.lighting.server.001
Tier: exact for the per-square numbers marked exact (checked square by square, `tests/oracle/render/check_lighting.py`); measured shapes and counts where stated; the picture is compared by tolerance
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)

## Behaviour

Every floor and object the client draws is multiplied by the colour of light on its square (Li12), and the picture then goes through the final pass (final-pass.md), which also carries the
season tint (Li13). The light of a square is the larger, per channel, of the *ground light* and of every light source that reaches it (Li9). The ground light of an open square follows the
climate: an ambient value, a night strength and a global light colour with an alpha (Li10, Li11); a square inside a building gets the ground light reduced by whole steps from where outdoor light
enters (Li19) and, if a room light is on, the room's own colour (Li17). Light sources are lamps with a radius and a linear falloff (Li8), switched wall lamps (Li15), fires (Li16), room lights (Li17) and
the hand torch (Li18). Squares the player has never seen carry no ground light (they read black, Li3) but are lit by sources (Li9). The weather changes the picture and, through the server's climate,
the climate numbers; it does not change the light of a square directly (Li14). The darkness the player has makes his view narrower: the cone value of vision.md V16 reads it (Li22).
The geometry of the field of view is in `spec/render/visibility.md`, rule F1, and `spec/render/vision.md`. Provenance: `spec/PROVENANCE.md`, entry `spec/render/lighting.md`.

First pass (2026-11-03): the numbers measured by the screenshot oracle at noon in clear weather. Second pass (2026-11-05): night, dusk, dawn, the seasons, weather, light sources, rooms and
the relation of the picture to the square light, measured with a client whose clock runs by itself, climate overrides on the client and a scene mod that places lamps, switches, fires, torches and
toggles doors and curtains.

## Inputs

The player's position and facing, the squares' flags (seen, can see, could see, outside, room), the climate numbers the client holds (ambient, night strength, desaturation, cloud, fog, precipitation,
the global light colour with its alpha), the light sources on squares the player has seen (lamps, switched lights, fires, a held torch), the state of windows, curtains and doors, the player's traits
(Night Vision, Eagle Eyed). The climate numbers come from the server's climate (spec/sim/calendar-climate.md C2 to C4 for the strengths, Li21 for the colour); on the client they arrive in a
packet about every 37.5 seconds and the client's values lag the server's by up to about a game hour at a 15 minute day (Li21).

## Outputs

A colour (r, g, b, each 0 to 1, held as bytes) for each square, the client's light colour of that square for player 0; the picture multiplies the sprite's colour by it per vertex (Li12).

## Rules

Li1. A square inside the player's field of view and seen (flags 2, 4 and 8 all set) has light (1, 1, 1) at noon in
     clear weather. Where a whole neighbourhood has light 1, the pixels equal the pixels of the same frame with
     lighting switched off: measured on 52 squares of `r_light_E` (mean of the pixel ratio 1.000 in red and green, 0.981
     in blue because of one square with an object; standard deviation 0.002 in red and green). Source: oracle, rend-g3
     (`r_light_E`, `r_light_full`; the debug switch that turns the lighting off; its name is in the scene files' `debug_options` and in `tools/oracle/README.md`).
Li2. At the edge of the field of view and next to unseen squares the per-square light takes the values 0.47, 0.50,
     0.67, 0.75 and the values near 0.23 and 0.31 as a group mean (flags 0 and 4: four squares and twenty-one squares
     within four tiles of the player in `r_light_dark`). The values 0.5, 0.67 and 0.75 are fractions with denominators
     2, 3 and 4 (an average over neighbouring squares' light, source only). The picture's brightness at the middle of such
     a square is about 59 percent (not seen, flag 0) and 76 percent (could see, flag 4) of its lighting-off colour: the
     relation between the square value and the pixels is not linear because the colour varies per vertex. Source:
     oracle, rend-g3 `r_light_dark` (listing and screenshot).
Li3. (quirk Q022) A square never seen and outside the cone has light 0 and is drawn black as to its floor; objects standing there are black
     or very dark (the fence at the top right of `r_light_dark` shows faintly), and tall objects whose picture reaches
     squares that are lit are only partly dark. Source: oracle (the black areas of `r_light_dark` against the flags;
     the object darkness is not measured, question R-lightobjects).
Li4. The sprite's colour at light 1 is not exactly its colour in the texture pack: the picture goes through a final pass
     (a contrast curve and a one-sixth-pixel filter) that moves bright pixels up and dark pixels down by about 10 of 255
     on average. The rule and its numbers are in `spec/render/final-pass.md` (F1 to F3); question R-colour is answered
     there. Lighting at full light multiplies by 1.0 before that pass.
Li5. (quirk Q022) Switching lighting off (the debug switch that turns the lighting off, and the debug switch that draws the vision polygon)
     makes lit squares and the edge squares draw at full colour, but squares that were never seen stay black in the
     frame (so the field of view cannot be made wide enough to show a whole scene with these two options): record
     this limit. For all pixel measurements in the other specs the sprites were placed inside the cone (the squares
     south-east of the player when the player faces south). Source: oracle, rend-g3 `r_light_full` against
     `r_light_dark`. No further fullbright option was found in the game's debug options; a Lua call that would mark
     every square seen has not been found (question R-fullbright).
     Update 2026-11-03 (fresh-state runs, `fresh-*`): the black squares of a frame with the lighting off are squares that have not been
     inside the player's view cone since their chunk loaded; a fresh run does not remove them, it removes the history the old goldens
     carried (which is why black areas differ between old and fresh shots of the same scene). Setting the squares' seen flag from Lua
     does not change them (flag 8 set, light stays 0; a discarded fresh run of `r_doorway` with the flag set on all squares within 30 tiles
     had 20.5 percent black pixels). Turning the hidden player through north, east, south and west before the shot (scene key
     `look_around`, 70 frames each) helped in one scene only: `r_doorway` has 3.3 percent black pixels against 10.7 percent in the
     old golden; in the open scenes at 10690, 9377 (r_cam, r_order, r_light_*, r_tree_*) the black share is unchanged, and
     150 frames per direction on `r_sprites` still left 34.8 percent black (the squares north of the road, beyond about eight tiles).
     Measured black share, old / fresh: r_doorway 0.107 / 0.033, r_house_out 0.133 / 0.224, r_roof_z1 0.001 / 0.651, r_indoor_full
     0.054 / 0.137, r_indoor 0.054 / 0.390, r_sprites 0.004 / 0.348, r_zoom 0.002 / 0.117, r_cam, r_order, r_light_dark and r_tree_behind
     equal (0.189, 0.346, 0.389, 0.232). In the old runs the player had spent minutes at the same place in earlier scenes, and the squares
     that were seen then stay lit. So for pixel comparison of the ground and the sprites the old shots with little black (r_sprites,
     r_zoom, r_roof_z1) are the better ones and the fresh shots are the right ones for object state (roof alpha, doors); a scene that
     needs both must make the hidden player dwell at the place (not measured how long). Question R-seen stays open in that form.
     Source: oracle.
Li6. Night, dusk and light sources are not measured: setting the hour with the clock function and overriding the
     climate values (the night strength to 1, the daylight strength and the global light intensity to 0) from client
     Lua changed the reported climate numbers (night 1, daylight 0) but not the per-square light or the picture
     (rend-g5, scenes `r_light_night2` and `r_light_dusk2`, pixel ratios identical to noon). The light of the world
     follows another input (probably the server's clock and the light engine); to measure night the scene must
     change the server's world time (question R-night).
     Update 2026-11-05: **resolved.** The earlier overrides moved the night strength, the daylight strength and the global light intensity, none of which the squares read; the squares read the
     *ambient* value and the global light colour (Li10, Li11). With an override of the ambient value the squares go dark at once; with the clock free (the scene key `clock: free`, the server
     advancing the climate by itself) the natural dusk, night and dawn reach the squares through the same numbers (Li21). The hour of the clock alone does nothing (a fixed climate state reads
     the same ground light at the hours 0, 4, 8, 12, 16 and 20).

Li7. **Lit light switches (wall lamps, ceiling lights).** A light switch object (listing type `LightSwitch`, tile type
     `lightswitch`, sprites of the `lighting_*` sets) that is switched on and has power draws a second sprite over its own:
     the sprite of the same tileset named with `on_` before the tile number (`lighting_outdoor_01_41` gets
     `lighting_outdoor_01_on_41`, a 44 by 212 pixel picture whose top rows hold the bulb and its halo, frame offset 15, 44 against
     the lamp's own 27, 56), at the same square, placed by projection S1 and blended with its alpha over the scene; the scene
     then goes through the final pass. The lit wall lamp at 10700, 9382 on the house east of the road (rend-g3 `r_doorway`,
     the picture in the stock frame has the bulb at 255 and a warm halo where the unlit sprite is grey) is reproduced by
     alpha-over of the on-sprite on the unlit scene: mean absolute error 6.8 of 255 over the 60 by 57 pixel box, 17.2 for the unlit
     lamp alone and 12.6 for adding the on-sprite instead (additive blending is wrong). Which objects count as lit: the sidecar
     `visibility.lights` rows (x, y, z, sprite, activated, shows_on_overlay; `fresh-doorway`): the wall lamp at 10700, 9382 is
     activated and shows its overlay (1, 1) at noon, like the lamps at 10693, 9380 and 10694, 9391 (`lighting_outdoor_01_37`,
     `_38`); the rule behind `shows_on_overlay` is source only: the square must have been seen by the player, and the switch
     must be activated and either run on a battery with charge or have electricity around it; a light that lights its whole
     room has the opposite sense (an unactivated room light shows its overlay while power is on), and street lights show only
     at night and with grid power. The grid power at the start of a default world is on (the sandbox shut-off day is after
     the start). Night is not measured (R-night): at noon the squares next to the lamp that are in view have light 1.0 like every square in
     view (the light colour cannot exceed 1.0 there), so no spill of the lamp's light can be seen; the lit lamp's own light
     on its surroundings is a night question.
     **Ordering and which lamps show (added 2026-11-03, renderer seam fix).** The on-sprite is ordered like any sprite of its own
     square: it comes after the square's other sprites and a nearer sprite covers it. A roof on the level above hides it
     as it hides the lamp itself (the owner saw a yellow-orange glow on dark roof tiles near the ridge in our frames: the first renderer
     drew the on-sprite over everything, ignoring that the roof covers the wall; stock frames where the house has no roof, `r_sprites`,
     `r_zoom`, show the glow, and the roof of ours covers it now). The sidecar rows `visibility.lights` of the fresh-state runs give
     `shows_on_overlay` per lamp: in `fresh-doorway` (player at 10700.5, 9383.5 facing south) only the wall lamp at 10700, 9382
     shows its overlay (1) and the lamps at 10693, 9380 and 10694, 9391 do not (0), although all three are activated (1); in the
     light scenes (player at 10690.5, 9377.5) the lamp at 10693, 9380 shows (1, 3.5 tiles away, in the circle) and the lamps at
     10700, 9382 and 10694, 9391 do not (0), the first being 10.5 tiles away behind the house, in the cone's angle but without a line
     of sight. Older runs of the same scenes (`rend-g3`, `ero-*`, `dwell-probe-*`) show 1 for lamps that the player had looked at
     earlier in the run. So `shows_on_overlay` is "the square is seen", which needs a line of sight past walls and remembers squares
     seen before; the renderer's cone without line of sight draws lamps the stock does not (the one at 10700, 9382 in the light
     scenes, now hidden by our roof but not in general). Not a quirk (a plain condition); the missing piece is the line of sight of
     `visibility.md` F1 (fog of war step). The statement above that the lamps at 10693, 9380 and 10694, 9391 show (1, 1) holds for
     the older run only.
     Checks (harness `render_scene`): zero glow pixels where a sprite of a level above the player covers the picture in every scene, and at
     least 800 glow pixels of the lamp beside the door in `r_doorway` (868 measured), so the lamp the stock shows is not lost with the ones it hides.
     Source: oracle (the frame and the listing) for the sprite, its placement, the blending and the three lamps; class E for the
     condition (marked above), not confirmed by a second oracle case.
     Update 2026-11-05: night is now measured: the lit wall lamp shines with radius 6 and colour (255, 200, 160) (Li15) and only when its square has been seen; R-night is closed by Li10, Li11 and Li21.

**Second pass (2026-11-05; spec writer and harness author, Track C; client oracle with a free clock, climate and colour overrides on the client, a scene mod that places lamps, fires,
torches, switches and toggles curtains and doors; server probes; a checker).** Scope of the numbers: the stock client, one player, level 0, the map around Muldraugh, the lighting on, clear
weather unless a rule says otherwise. Terms: the *ground light* is the colour the client holds for an open square that the player has seen and could see (flags 4 and 8, outside, nothing on it);
a *byte* is a light component times 255, floored; "the doorway house" is the house east of the road at 10692 to 10699, 9378 to 9391 with its door at 10700, 9383. The evidence of each rule is
the run named (golden folders `lt-*` under `.local/golden/screens/`, not committed) and the section of `tests/oracle/render/check_lighting.py` that reproduces the count; "exact" means every
listed square or case agreed.

**The light of a single source**

Li8. **A plain light source** of radius R (whole squares) and colour c lights its own square with c and every other square with c times max(0, 1 minus d/R) per channel, where d is the *octagon
     distance* from the source's square: the larger of the two absolute offsets in squares plus 0.41421357 times the smaller (along an axis d is the number of squares; on a diagonal 1.41421357 times that).
     The value is computed in 32-bit floats and the byte is the floor of 255 times it (a third of 255 reads 169, not 170). Radius 1 lights only its own square. Exact: sources of radius 1, 2, 3, 4, 5, 6, 8 and 10
     and colours red, green, blue and white on the empty field (scene `r_lt_lamps`, 17 phases of 543 listed squares; run lt-e8, section lamps): every listed square. A plain source takes its colour as
     whole numbers per channel (0.5 and 0.78 read as 1: the half-grey and the warm test sources read as white). Source: oracle.
Li9. **Sources and the ground light do not add: each channel takes the largest.** Two sources at one square give one source; two sources four squares apart read the larger of the two at the middle (101 and 101 give
     101, not 202); a red and a blue source give red where only red reaches and blue where only blue reaches; a source over lit ground reads the larger of the two (a white source of radius 5 over ground 184:
     184 where it gives less, up to 255 at the source). A source lights squares the player has not seen (an unseen square beside a lamp reads the lamp's light, not black); the ground light is carried only by squares
     that were seen and could be seen. The unseen squares that touch seen ones read a quarter, a half, two thirds or three quarters of the ground (Li2's fractions: 92 and 122 beside the ground 184): 119 of 119 such
     squares. Exact: 9,112 of 9,112 squares seen and could-see in each of the two lamp scenes (ground 0 and ground 184). Source: oracle (lt-e8).

**The ground light**

Li10. **The ground law (exact).** The ground light of an open square is, per channel, `byte = floor(255 x min(1, M x G))` with `G = 0.3 + 1.7 x A + 0.1125 x N x (1 - A)`, where A is the climate's
      ambient value and N its night strength (both 0 to 1, as the client holds them) and M is the colour factor of Li11 (1 for a white colour). G is 0.3 at ambient 0 by day and 0.4125 at ambient 0 at full night; it
      reaches the cap 1 at ambient 0.412 by day and 0.370 at full night, and the ground stays at its cap above that. With a white colour the ground reads, for ambient 0, 0.1, 0.2, 0.25, 0.3, 0.4 and 0.5:
      night 0: 76, 119, 163, 184, 206, 249, 255; night 0.5: 90, 132, 174, 195, 216, 255, 255; night 1: 105, 145, 186, 206, 226, 255, 255. Exact: 87 combinations of ambient 0 to 0.7 in steps of 0.025 at night
      0, 0.5 and 1 (`r_lt_sweep`, run lt-e8): 87 of 87; the same state at eight places (the empty field, the road, the doorway, a yard, the house, the north, two far places), three states each (`r_lt_loc_*`, lt-e6): 24 of 24,
      so the light does not depend on where the player stands. The constant of the night term is fixed by the data to 0.1124 to 0.1129. The night strength, the daylight strength and the global light intensity do
      not move the squares by themselves (overriding each of them alone at a fixed ambient changed nothing); the hour of the clock does nothing either. The squares follow a change of the ambient value after up to
      about 100 frames (1.7 s at 60 frames a second) and then change in one step (traced every 6 frames, run lt-e5/lt-e7); a change of the night strength alone shows within 12 frames. Source: oracle.
Li11. **The climate colour.** The climate holds a global light colour with red, green, blue and an alpha, an exterior one and an interior one. The interior colour changes no square (white, grey and the night colour
      give identical room squares). The exterior colour reaches the squares like this: its alpha (held to 0 to 1) is a blend from white to the colour, `M = 1 - alpha x (1 - c)` per channel, and **the colour's red reaches the
      squares as blue and its blue as red** (a pure red colour lights the ground blue; green stays). Exact: white, three greys, red, green, blue and black at alpha 1 (9 of 9, run lt-c1); alpha 0, 0.4, 0.8, 1 and 1.5 for
      the grey 0.31 at night and white by day (10 of 10, lt-e6; alpha 0 gives the white result, alpha above 1 acts as 1); the game's own night (grey 0.31, alpha 0.8, ambient 0, night 1) reads 47, and the same numbers
      put back by an override with alpha 1 read 32 (7 of 7, lt-e5). Natural samples: 22 hourly dusk/dawn values of the whole-day trace are in the table of Li21. Source: oracle (scenes `r_lt_c_*`, `r_lt_al_*`, `r_lt_id_*`;
      server probe `l5_colour_alpha`, which shows the game's colours as r, g, b and alpha: night exterior 0.31 grey with 0.8, interior 0.105, 0.1125, 0.3875 with 0.4).
Li12. **Objects take the square's light (exact to 0.004).** On a lit square every sprite (walls, a door, a window, furniture, a floor piece) is its lighting-off colour times the square's light before the final pass:
      with the final pass's contrast undone, the median ratio of lit pixel to unlit pixel is 0.298, 0.466, 0.639, 0.807 and 0.976 at the ground lights 76, 119, 163, 206 and 249 (0.298, 0.467, 0.639, 0.808, 0.976 expected;
      20,741 pixels of ten sprites, `r_lt_obj_on`, `r_lt_obj_off`, lt-e6). The relation is the same for all three channels. This answers R-lightobjects for lit squares and the 17 percent darker doorway door: with the
      lighting off the door is the sprite of objects.md D2a; lit it is that sprite times the square's light like every object. Source: oracle.

**The picture, season and weather**

Li13. **The season tint is the climate's desaturation value times its daylight strength.** After the final pass of final-pass.md (F1, F2) the whole picture is moved toward its own luminance by `w = d x daylight`, d the climate's
      desaturation value and daylight its daylight strength (both as the client holds them): `out = (1 - w) c + w Y(c)`, with the luminance weights of F1 (0.2126, 0.7152, 0.0722); F1's own 10 percent desaturation stays and the two combine as
      `1 - 0.9 (1 - w)`. The tint is the same for every colour and every brightness (the chroma ratio of the January picture against the July-valued one is 0.678 in each of five luma bands and for green-dominant and red-dominant pixels alike).
      It vanishes at night (daylight 0). Measured in worlds started in January, July and October (`--sandbox StartMonth`), lighting off, the doorway scene with d overridden to 0.038, 0.36 and 1.0 and natural: the weight read from the chroma
      ratios is 0.978 (January, daylight 0.979) and 0.851 (July, daylight 0.851), and the natural October picture (d 0.239, daylight 0.872) reads the ratio 0.819 that the rule predicts (0.818); the model reproduces 99.7 to 100 percent of the
      840,000 pixels of each picture within 2 of 255 (January natural 842,995 of 845,236; d = 1: 844,159 of 844,215; July d = 0.36: 834,850 of 838,468; October natural 837,642 of 840,172; sections season and finalpass of the checker; runs lt-p1b, lt-q7, lt-p10). The
      first measurement of this rule (the climate overridden to the daylight strength 0.5, runs lt-e2 and lt-e11) gave "half the value" because the daylight strength was 0.5 there: 98.5, 98.6 and 98.8 percent of 794,377 pixels within 2 at d = 0.35, 0.7 and 1.0,
      the sprites of r_sprites best fitted by a total desaturation of 0.10, 0.25 and 0.54 at d = 0, 0.35, 1.0 (model 0.100, 0.258, 0.550). The ambient, night strength and global light intensity leave the lighting-off picture unchanged.
      Answers R-seasonlight: d follows the date and the weather. Its value at noon on the 14th of each month in the server probe `l1_light_climate` (a day per month in ten-minute steps; `l1_clear` is the same with the climate cycle set to no weather, which still has
      fog days): fair days January 0.35, February 0.28, March 0.22, April 0.15, May 0.08, June 0.01 to 0.05, July 0.05, August 0.12, September 0.19, October 0.25, November 0.32, December 0.39; a fog day is 0.76 to 0.80 (fog 0.94 to 1.0), rain adds about 0.05 and
      heavy snow about 0.2 in the forced-weather probe (Li14) but nothing in the sandbox's endless rain and snow. With daylight 0.85 to 0.98 the tint moves the colours 3 percent toward grey in July, 22 percent in October and 34 percent in January. Source: oracle
      (`r_lt_fp_*`, `r_lt_spr_*` in lt-e11; `r_doorway`, `r_lt_m_*` in lt-p1b, lt-q7, lt-p10).
Li14. **Weather.** The weather floats do not change the light of the squares: cloud, fog, precipitation and wind at 0.25, 0.5, 0.75 and 1.0 with the lighting on and off (32 pictures, `r_lt_wx_*`, lt-e6) leave the ground light
      at 184 (the law at ambient 0.25): 32 of 32. They change the picture: **cloud** multiplies it on average by 1 - 0.2 x cloud (the slope of the picture against the clear picture through the origin is 0.949, 0.900, 0.851 and
      0.803 at 0.25, 0.5, 0.75 and 1.0), unevenly (a drifting shadow pattern; mean absolute residual 1.9 to 7.5 of 255); **fog** blends it toward a pale grey-blue (about 230 of 255), a pixel keeping 0.53, 0.29, 0.16 and 0.10 of itself
      at fog 0.25, 0.5, 0.75 and 1.0 (the mean red moves by +38, +57, +66 and +70; the line fits leave a residual of 10 to 17 of 255, the amount depends on the pixel); **rain** adds a streak pattern (mean +0.2 to +1.2 at 0.25
      to 1.0); **wind** changes nothing (0.12 mean absolute change). The server's weather moves the climate numbers (server probe `l2_light_weather`, a custom weather period started at noon, read 90 game minutes later):
      rain of 0.1, 0.3 and 0.6 (1.0 gives the same as 0.6): precipitation 0.01, 0.08, 0.14, cloud 0.40, 0.48, 0.52 (0.38 clear), desaturation 0.045, 0.077, 0.094 (0.038 clear), ambient 0.83 to 0.84 (unchanged), colour
      0.520/0.528/0.559, 0.493/0.510/0.540, 0.470/0.496/0.525 (0.529/0.533/0.562 clear); snow of 1.0: precipitation 0.59, cloud 0.87, desaturation 0.246, ambient 0.735, colour 0.452/0.334/0.347. By Li10 and Li11 (alpha about
      0.76) the noon ground under rain stays at its cap of 255 and under snow of 1.0 falls to about 199, 195, 230. An admin value of fog or cloud set on the server changes those floats but not the colours. On the client with the clock free (run lt-e17, `--sandbox DayLength=1`, a rain of 0.6 started at 10:00 and read at 14.2) the numbers are precipitation 0.18, cloud 0.40, desaturation 0.117, colour (0.619, 0.652, 0.624) with alpha 0.74 and ambient 0.86,
      and the ground at the open square stays at its cap, 255, as the law says (that rain was the day's own weather: a custom weather period started on the real server by the scene did not build up in three game hours either, in two runs, lt-e17 and lt-e19:
      precipitation stayed 0). The weather the sandbox's climate cycle forces does build up (runs lt-w3 endless rain, lt-w5 endless snow, from 19:30 to 23:40 at a 15 minute day, traced every 150 frames): rain gives precipitation 0.16 to 0.47, cloud 0.10 to 0.15,
      the colour (0.589, 0.620, 0.646) alpha 0.79 at 20:00 (a clear evening has (0.743, 0.459, 0.558) with 0.83), desaturation 0.039 (not raised by the rain), and the ground at 23:00 reads 207/197/193 where the clear evening reads 167/185/219;
      snow gives precipitation 0.27 to 0.49, cloud 0.13 to 0.22, the colour (0.691, 0.513, 0.587) alpha 0.82 at 20:00 and the ground 196/178/212 at 23:00. In both runs the law of Li10 and Li11 on the client's numbers reproduces every traced sample (65 of 65 each, within 3 bytes,
      checker section day), as it does the clear evening and the whole day. Source: oracle.

**Light sources of the world**

Li15. **A lit outdoor wall lamp** (the `lighting_outdoor_01_*` sprites with an on-sprite, Li7) is a source of Li8 with radius 6 and colour (255, 200, 160) of 255. Switching the lamp at 10700, 9382 off changes 21 squares of the
      doorway scene at night, each equal to the larger of its unlit value and this lamp's light: 21 of 21 (lt-e8, section switch). Of the 101 listed squares inside its radius 78 read the model and 23 read 0
      (19 inside the house beyond its wall, 4 outside, none seen): **light does not pass a wall**; the rule for the squares behind is the line of sight (open, R-lightflow). The lamps at 10693, 9380 and 10694, 9391 and
      the room lights of the other rooms made no difference when switched, because their squares were not seen from the doorway: **sources on squares the player has not seen do not light** (as `shows_on_overlay` of Li7). Source: oracle.
Li16. **A fire** (a burning fire object on a square) is a source of Li8 with radius 5 and colour (255, 89, 0): the square under it reads 255 and 89 (the blue stays at the ground), 204 and 71 one square away. Exact: 225 of 225
      squares within seven of it, at night with ground 32 (lt-e8, section source). The fire was made by a script on the client (no campfire object, no fuel). Source: oracle.
Li17. **A room light** (an indoor light switch of the kind that lights its whole room, sprite `lighting_indoor_01_1`, switched on with the power on) gives every square of its room one colour, (229, 216, 209) of 255, whatever the
      distance to the light (25 squares of the first room of the doorway house), and the squares on the room's edge read a half (114, 108, 104) or two thirds (152, 144, 139) of it where they touch squares the light does
      not fill. Exact: 37 of 37 room squares that switching it off changes are that colour or one of those fractions. Another indoor light (sprite `lighting_indoor_01_3`) shines out of the house through a window: a source of about
      radius 7 to 8, nearly white, lighting 31 squares outside (not fitted by Li8 with any single colour: 75 mismatches, open R-lightflow). Source: oracle (lt-e8 `r_lt_switch`).
Li18. **A hand torch** (a held torch, switched on) lights a lobe in front of the player, white, and nothing beside or behind him, the player's own square excluded. At night (ground 105) facing east the lit squares start at 1 square ahead,
      are full white (255) to 11 or 12 squares on the axis (blue 239 at the 12th), 210 at 13, 145 at 14, the ground from 15; the width is plus and minus 3 squares at 3 squares ahead (255), 4 (197), 5 (117); plus and minus 6 at 8 squares
      ahead (255), 7 (230), the ground at 12 to the side; the half angle is about 50 degrees (full strength to 50, falling to the ground by 60). 189 squares are above the ground facing east and 192 facing north (the same lobe turned).
      With the ground at 226 (ambient 0.3) the torch reads 255 where it reaches. The edge is a measured shape, not a law: a cone of 5 x (1 - d/15.75) clipped to 1 with an angular fall from 55 to 60 degrees leaves 262 of 3,856 squares off by
      more than two bytes (open R-torch). The battery drain and the strength of the beam against the item's condition were not measured. Source: oracle (`r_lt_torch_E`, `r_lt_torch_N`, lt-e8; the torch is made and equipped by a script).

**Rooms, windows and doors**

Li19. **Daylight flows into buildings (exact for the room squares it reaches).** A square inside a building that no lamp or room light reaches carries a *flowed* value: the outdoor squares hold the ground light;
      the value of any other square is the largest value over its four orthogonal neighbours minus 16 bytes (0.0627), so it is the ground light minus 16 for every orthogonal step on the cheapest path from an
      outdoor square (the loss does not depend on the ground light nor on the interior colour: white, grey and the night colour give identical rooms; a value cannot go below 0). A step between two squares is
      allowed where the sight test of vision.md lets sight pass the edge: a wall edge stops it; an open window passes it; an open door passes it, a shut door stops it (the doorway house's front door stands on an outdoor square, so it
      makes no difference whether it is shut); **a shut curtain lets one third of the light through and costs no step** (the window square holds a third of the light that stands outside it: 82 at the
      ground 249, 25 at 76, 34 at 105, 54 at 163 when no open route gives more; the floor of the float arithmetic reads one byte low at 249 and 105), and the squares behind it lose 16 a step as usual; the
      square of an open curtain is one step from outside. A square takes the larger of this flow and of every lamp's light (Li9). Exact: every one of 544 seen room squares of the 16 window phases of the
      doorway house at the ground 249 (the curtains one at a time and all shut, the four inner doors one at a time, the front door open and shut; run lt-e6) and 750 of the interior phases (curtains shut,
      lights off, ground 76 to 255, three interior colours; run lt-e8) are at least as bright as the flow and 528 and 681 of them equal it to one byte; the others are lit by a lamp or a room light (the
      room light colour 229 of a second house, the wall lamp's spill through the doorway, Li15, Li17). Checker section `flow` (model `tests/oracle/render/flow_light.py`). This replaces the first
      four-neighbour count (112 of 132) and the step rules of the earlier draft: the squares "one step brighter beside closed inner doors" were the shut curtain's third and the doors' sight rule, and the
      13 unexplained squares are explained. Remaining: the north-east room of the doorway house with all its curtains and doors shut keeps a gradient (17, 25, 33 beside 50, 66, 82) that the flow does
      not give (3 squares of 33 in two phases). Source: oracle (lt-e6 `r_lt_win_day`, lt-e8 `r_lt_in_*`).
Li20. **Night: lamp light through windows.** Light from lamps outside enters the rooms through windows with their curtain open and is stopped by shut curtains and walls: shutting all curtains at night changes 54 squares of the doorway scene,
      24 of them room squares (the squares at the windows at 10694, 9380 and 10696, 9391 fall from 102 and 114 to 0; a row of the south room goes 163, 163, 150, 117 to 130, 94, 57, 38). A lit indoor light shines out the same way (Li17).
      The rule behind it (the path of the light) is open, R-lightflow. Source: oracle (lt-e6 `r_lt_win_night`).

**Time of day**

Li21. **The ground light by the hour (default start, 9 July 1993).** The ground light of a day is the law of Li10 and Li11 applied to the climate numbers of the hour: ambient and night strength follow calendar-climate.md C4 (the ambient value equals the daylight strength, which is (1 - night strength) x about 0.86 in fair weather), the colour is the climate's exterior colour with its alpha (0.75 to 0.8), whose red, green and blue move through the day in straight pieces (on the traced day red rises from 0.54 at 7:00 to 0.74 at 21:30 and blue falls from 0.69 to 0.39; a cloudier day stays nearer a grey: the server probe `l1_clear` has red 0.44 to 0.70 and blue about 0.60 all day) and hold a grey 0.31 (0.29 to 0.33 by the night's moon and cloud) from about 23:50 to 4:30. Measured on the whole-day trace (run lt-day3, the doorway scene, an open lit square, DayLength 1,
      client hour with the client's lagging climate): ground bytes red/green/blue at the client hour: 4.0 to 4.5: 47/47/47; 5.00: 66/66/66; 5.27: 114/113/111; 5.47: 140/138/135; 5.73: 195/192/183; 6.00: 223/218/207; 6.27: 255/255/249;
      from 6.5 to 21.4 white 255; 21.47: 228/255/255; 22.00: 224/255/255; 22.27: 215/250/255; 22.47: 207/238/255; 22.73: 183/205/247; 23.00: 167/185/219; 23.27: 133/143/162; 23.47: 115/121/134; 23.73: 77/79/83; 0.00: 58/59/60; 1.0 to 4.0: 47/47/47.
      Inside the doorway house (41 listed room squares, the curtains and doors as the world made them; the red channel; run lt-day4, ground / room minimum, median, maximum): 5.00: 66 / 8, 42, 169; 5.47: 139 / 59, 107, 169; 6.00: 221 / 141, 173, 205;
      6.47 to 20.0: 255 / 175, 207, 239; 21.47: 238 / 158, 190, 222; 22.27: 224 / 144, 176, 208; 22.73: 189 / 109, 141, 173; 23.27: 136 / 56, 104, 169; 23.73: 77 / 13, 45, 169; 0.53 to 2.0: 47 / 2, 31, 169 (the 169 is the square beside
      the outdoor wall lamp). By day the rooms keep the ground minus 16 to 80 (Li19), at night they fall to the ground minus 16 to 45 and below. The blend between the hours is the climate's: the ground follows the numbers continuously (Li10),
      the room follows the ground.
      The daylight is therefore a cap of 255 from about 6:30 to 21:20 and a ramp of about 1.5 hours either side; the colour cast at the ramps is warm at dawn and cold (red first to fall) at dusk because of the red-blue reach of Li11.
      The law reproduces the whole day: in the second trace of the same scenes (run lt-day4, the colour alphas recorded; two stretches of the day, 276 samples of an open lit square every 150 frames) 226 samples equal the law applied
      to the numbers the client held at that frame to the byte, 274 are within 3 bytes, and all 276 are within 3 bytes of the law at that frame or 150 frames before (the ground changes in one step up to about 100 frames after the numbers, Li10;
      the largest single-frame difference, 26 bytes, is such a step at the dusk ramp). The colour alpha moves between 0.75 and 0.80 through the day. The client's climate lags the server's: a jump of the server's hour reaches the client's
      numbers after one to two packet periods (37.5 s each), measured as the whole of the first game hour after a jump. The colour's course by season is a table, not a formula (colour keys per season open, R-lightcolours). Source: oracle.

**Darkness, traits and the player**

Li22. **Darkness narrows the view (vision.md V16, V26, V28; measured, the law is not closed).** The cone value (read from the can-see flags with the law of V27: cos of the half angle = 1.0688 - value / 180) falls with the ground light.
      Open field, white colour, the cone listed 240 frames after each state (run lt-e11, scene `r_lt_vc_plain`, and lt-e16): the darkness term L = (144 - value) / 126 against the ground byte g at the player: g 249: 0.017; 226: 0.111; 206: 0.187;
      186: 0.274; 174: 0.317; 163: 0.358 (each within 0.007 of one minus g/255); g 145, 119, 105, 76 (dark states): 0.398 in every case (value 93.8, half angle 56.8 degrees), though one minus g is 0.43 to 0.70; the natural night
      (g 47, the game's colour, after 50 seconds, lt-e9): L 0.455 (value 86.7, half angle 46.1 degrees); dawn (g about 150, lt-e9): 0.30 (106.2). The cone follows a change within one phase of 240 frames in both directions: ten identical dark
      phases after a bright one read 93.8 each time, four bright phases after them read 144 each time (lt-e16, scene `r_lt_vd`); one earlier grid phase that read a stale 141.8 right after a bright state is not reproduced there (R-darkness).
      The term is not held to the night strength outdoors (V16 says it is): at night strength 0 and ground 163 it is 0.358. A second grid (run lt-e25, scenes `r_lt_vg_*`: the colour a grey of 0.15, 0.3, 0.5 and 0.7, ambient 0 to 0.3, 16 states,
      ground 11 to 144) shows that the term is not a function of the ground byte: it is 0.398 (the plateau) at all 14 states with ground 11 to 103, whatever the ambient (0 to 0.3), and below the plateau only at ambient 0.2 and 0.3: 0.358 at ambient 0.2
      for the grounds 114 and 163 (one minus the white ambient gain 0.64 is 0.36), and at ambient 0.3 0.235 for the ground 144 (grey 0.7), 0.187 for the ground 206 (white), 0.398 for the grounds 61 and 103 (greys 0.3 and 0.5). So the brightness the cone reads
      depends on the ambient value and on the colour together (not on the byte the square lists); the plateau 0.398 (value 93.8, half angle 56.8 degrees) is the least cone a dark scene gives in the override scenes, while the natural night (ground 47,
      colour grey 0.31 with alpha 0.8, after 50 seconds) gives 0.455. Eagle Eyed adds 16 to 19 to the value at a daylight strength of 0.5 (36 x 0.5 = 18, V26) in every state of the grid and does not change the ground. Source: oracle (lt-e9, lt-e11, lt-e16, lt-e25).
Li23. **Night Vision holds the ambient value up to 0.2 (exact).** With the trait the ground follows Li10 with `A = max(ambient, 0.2)`: in the 13 states of the grid (ambient 0 to 0.4, night 0 to 1; run lt-e12, scene `r_lt_vc_nv`) the ground
      reads 163 to 186 where the plain law gives 76 to 105 (ambient 0), 163 and 186 at ambient 0.1 and the plain law above ambient 0.2: 13 of 13 equal the law with the raised ambient. At the game's night (grey 0.31, alpha 0.8, ambient 0, night 1)
      the ground is 83 instead of 47 and the cone value 127.4 against 86.7 (lt-e9). This is the "ambient minimum" of the trait. Eagle Eyed and no trait leave the ground at the plain law (26 of 26 states, lt-e11). Source: oracle.

**Machines**

Li24. **A generator replaces the grid.** In the doorway house at night with the grid power switched off the room light of Li17 is out (0 squares read the room colour, against 26 with the power on); with a generator started
      two squares beside the house the listing is back to the grid-on values on every square (346 of 346 equal). The outdoor wall lamp of Li15 stayed on with the grid off in the same pictures (its peak square read 255, 200, 160
      in both), so its state does not follow the grid flag set by the script. Source: oracle (lt-e11, section generator).
Li25. **Vehicle headlights (measured, shape open).** A vehicle made by the server (a car script, the battery filled) with its headlights switched on lights nothing while its engine is stopped (headlights reported on, battery full, 46 squares above the ground,
      the same as without the car; lt-e22). With the engine put into its running state as well (no driver) the headlights light squares: the beam seen by the client at night (ground 32) is two squares at 251, 213, 187 (the colour 0.984, 0.835, 0.733 almost
      at full strength), their neighbours at 132, 114, 102 and two squares at about 59, 54, 51, all within five squares of the car, which stood at 10655, 9309 facing south (lt-e23, lt-e24); the rest of the 51 squares above the ground in that listing belong to the
      street lamp at the west edge. The beam is short and small; its orientation relative to the car, the cone and the range with a driver, the tail lights and the car interior light were not measured (R-vehiclelight).
      Source: oracle (lt-e22, lt-e23, lt-e24).

**What the server needs to know**

Li26. The light of a square is a function of the climate numbers the client holds, the sources on squares it has seen, the map and the player's traits; none of it is computed or stored by the server except the climate (the strengths and the colour
      with alpha, sent in the climate packet), the grid power state and the world clock. Where it feeds simulation: the cone value of V16 reads the brightness of the player's squares (Li22), and zombie sight by light is a client-owned rule
      (sim/client-rates Z7: the spot distance by light and weather is not measured here). A server that runs no client needs only the climate values and the cone terms, not the squares.


## Open

R-lightflow (rooms): the exact path of light into and through buildings (Li19 to Li20): the step count of daylight (112 of 132 squares by the four-neighbour rule), why the squares beside closed inner doors are one step
brighter, light through glass doors, the shape of a lamp's light behind a window (Li17's second indoor light), the walls that stop an outdoor lamp (Li15: 23 of 101 squares). R-torch: a law for the torch lobe (Li18) and its battery.
R-vehiclelight: the headlight cone and range of a driven vehicle, the tail lights and the car interior light (Li25). R-generatorlight: the range of a generator's power and the lights it powers other than the room light. R-lightcolours: the climate colour (the exterior colour and its alpha) as a function of date, hour and weather:
only tables are known (Li13, Li14, Li21); the clouds of a weather period tint it (reddish, greenish, bluish, purplish cloud colours exist in the game's weather data), which is why the colour on a day with cloud differs from a clear day's. R-darkness: the brightness the cone value reads (Li22): it follows the ambient value and the colour, not the listed byte; plateau 0.398 in the dark, 0.455 at the natural night. R-history: an earlier set of runs read the night lift of Li10 as 0.0375 (ground 86 instead of 105 at ambient 0, night 1) after the
client had spent time in a night scene with a free clock; fresh runs, the sweeps and all place runs give 0.1125 (105). The cause is not found; the harness always uses fresh runs. R-fullbright remains as in Li5.
Not measured: lighting on levels above 0, the lights of a character-held lantern or lighter, the campfire object and the stove, street lamps (map objects with their own sprites), the moon's phase (the night colour moves
between 0.25 and 0.33 grey), the sandbox night length and darkness options, split screen, the effect of glasses and other worn items on the picture.

## Ranges and edge cases

- Weather other than clear: the floats do not move the squares (Li14); rain and snow move the climate numbers (natural client runs pending).
- Alpha above 1 acts as 1; a colour channel above 1 is not exercised; a light colour of 0 leaves the ground at 0 (Li11, black).
- A radius below 1 or a source on a level above 0 are not exercised. The light values listed are for player 0 with one player and no split screen.

## Randomness

None in the light itself. The colour of the climate depends on the weather of the day (random, calendar-climate.md C6) and the doors and room lights of a house are random per run (objects.md D4 to D8), so scenes that need a state
set it (the scene mod's actions) instead of reading it.

## Lua-visible API

`IsoGridSquare:getLightInfo(playerIndex)` (returns a colour with `getR`, `getG`, `getB`), `getClimateManager():getClimateFloat(id)`
with `setEnableOverride`, `setOverride`, `ClimateManager.FLOAT_*` ids (`FLOAT_AMBIENT` is the one the squares follow), `getClimateManager():getClimateColor(ClimateManager.COLOR_GLOBAL_LIGHT)` with `setEnableOverride` and
`setOverride(ClimateColorInfo, 1)`, `ClimateColorInfo.new()` with `setExterior(r, g, b, a)` and `setInterior(r, g, b, a)`, `getClimateManager():getGlobalLight():getExterior()` (prints as `Color (r,g,b,a)`; the alpha has
no working getter), `getGameTime():setTimeOfDay(hour)`, `IsoLightSource.new(x, y, z, r, g, b, radius)` with `getCell():addLamppost(source)` (colours as whole numbers), `IsoLightSwitch:setActivated(bool)` and `switchLight(bool)`,
`IsoDoor`/`IsoCurtain:ToggleDoorSilent()`, `IsoWorld:setHydroPowerOn(bool)`, the player's inventory `AddItem("Base.HandTorch")` with `setPrimaryHandItem` and `setActivated(true)`.

## Harness

`python3 tests/oracle/render/check_lighting.py` (model: `tests/oracle/render/model_light.py`, reader: `light_reader.py`). Sections and their last counts on this machine: lamps 18,224 of 18,224 squares and 119 of 119 edge squares; sweep 87 of 87;
colours 9 of 9; places 24 of 24; alpha 10 of 10; natural night 7 of 7; natural traces 601 of 601 (a whole day, a clear dusk, endless rain and endless snow; within 3 bytes of the law at the frame or the frame before; 356 exact); objects 5 of 5 light levels; weather 32 of 32; fire 225 of 225; wall lamp 21 of 21; room light 37 of 37; generator 346 of 346 squares and 2 of 2; Night Vision 13 of 13 and the plain law in 26 of 26 states (all 0 differ); informational counts for the season tint (99.7 to 100 percent of the pixels of seven pictures), cloud,
the torch lobe, daylight in rooms and the lamp's blocked squares. The scenes are made by `tools/oracle/screen_scenes/make_light_scenes.py` and run by `tools/oracle/screens.py` (commands and run ids in `tests/oracle/render/LIGHTING_NOTES.md`);
the server probes are `tests/oracle/sim/probes/l1` to `l5`. The first-pass harness (`r_light_dark` and its facings, the listing exact inside the cone and 0.05 at the edge, screenshots by `draw-order.md` Harness 3 over the mask of squares with
light 1) is unchanged.
