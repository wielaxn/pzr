# Lighting and darkness

**DRAFT 2026-11-06, still being extended** (first pass 2026-11-03: Li1 to Li7; second pass 2026-11-05: Li8 to Li26; third pass 2026-11-06: Li10, Li18, Li19, Li21 to Li27; open points are listed in "Open" below; working notes in
`tests/oracle/render/LIGHTING_NOTES.md`).

Ledger ids: render.lighting.square.001, render.lighting.fullbright.001, render.light.switch.001, render.lighting.ground.001, render.lighting.source.001, render.lighting.colour.001,
render.lighting.object.001, render.lighting.season.001, render.lighting.weather.001, render.lighting.room.001, render.lighting.torch.001, render.lighting.timeofday.001,
render.lighting.darkness.001, render.lighting.generator.001, render.lighting.vehicle.001, render.lighting.server.001, render.lighting.moon.001, render.lighting.nightdarkness.001,
render.lighting.levels.001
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
      so the light does not depend on where the player stands. The constant of the night term is fixed by the data to 0.1124 to 0.1129: **it is 0.15 times the moon's float of the date** (0, 0.25, 0.5, 0.75, 1 over the eight phases of the moon, Li21;
      0.75 on the default start date, which gives the 0.1125), so the 0.0375 of the early runs (ground 86 at ambient 0, night 1) was a later date with a crescent moon (float 0.25), not a hidden state (R-history closed): the runs that read 86 and 95 had a free clock that
      carried the world's date a few days on from the start (the sidecar's erosion day 15 and 12), and where the sidecar's moon float was recorded (0.5, run lt-r11) the ground was 95 = 76 + 0.075; the runs started on the start date read 105 every time
      (a new moon has no lift). **The sandbox option 'darkness during night'
      (1 pitch black, 2 dark, 3 normal = default, 4 bright) changes the base**: `G = b + (2 - b) x A + 0.15 x moon x N x (1 - A)` with b = 0, 0.14, 0.30 and 0.50 for the options 1 to 4 (ground at ambient 0 and night 0: 0, 35, 76, 127;
      at ambient 0.5 and night 0 all four read 255 or just under: the ambient rise is what is left up to 2.0 at ambient 1). Measured over ambient 0 to 0.5 in steps of 0.05 at night strength 0 and 1 for the options 1, 2 and 4 (66 states,
      runs lt-ndw1, lt-ndw2, lt-ndw4): every state within one byte (63 to the byte; the three that miss are one byte low); the option does not change the server's climate numbers (the night values 0 ambient, night 1, intensity 0.4 and colour 0.25 to 0.33
      grey are the same for the options 1 and 4, probe `l1` with `NightDarkness`), it is read by the client's lighting. The sandbox option for the length of the night (values 1 and 5 against the default) leaves the server's day curve unchanged (the hours at which the ambient value passes 0.5 are 5.6 to 5.8 and 19.7 to 22.9 in all three
      probe runs, the same as the default): it does not move the light numbers. The hour of the clock, the night strength, the daylight strength and the global light
      intensity still do not move the squares by themselves. The night strength, the daylight strength and the global light intensity do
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
Li18. **Held light items (exact on 12,154 squares).** A light item in a hand of the player (primary, secondary or both: the same light) that is switched on, or that burns by itself (a candle, a lit lantern), lights the squares round
      the player; a switched-off item and one with no charge left light nothing. The strength of a square at `ahead` squares in front of the player's facing and `side` squares to the side is `K x strength x (cos a - dot) x (1 - (d / range)^2)`,
      held between 0 and 1 and zero from the range on; `d` is the octagon distance of Li8 from the middle of the player's square, `a` the angle between the facing and the line to the square (the facing is exactly east, north, south or
      west: no tilt), `K` = 2.296 (2.294 to 2.300 reproduce every square within one byte), and the item's own numbers: strength, range in squares and dot. **An item that is not a cone (candle, lighters, lanterns) has no angle: the factor
      (cos a - dot) is replaced by 0.5, and the squares in a wedge straight behind the player (cos a at most about -0.8, between -0.894 dark and -0.707 lit) stay dark.** The colour of every held light is (255, 210, 180) of 255: each channel is the
      strength times that colour, held to 1 (a strength above 1 turns the square white where the green and blue still fall short: the lobe's edge is warm). Only squares the player can see (flag 2) are lit; the player's own square is not
      lit by a cone item. **The light adds to the ground light per channel (held to 1)**: over the ground 76, 119, 163, 206 and 249 the hand torch squares equal ground plus torch in 6,495 of 6,495 squares; unlike a lamp (Li9) it does
      not take the larger of the two. Items measured (the item scripts of the install hold the same numbers as light strength, light distance, torch dot and a cone flag; the Lua-visible getters of the item return them): hand torch
      1.8, 15, dot 0.5 (a half angle of 60 degrees: the strength reaches zero there), full white (255) to 10 squares on the axis, 243 at 11, 190, 131, 68 at 12 to 14, nothing from 15; angled flashlight (and army one) 1.5, 15, 0.5; long torch 2.0, 25,
      0.66 (to 24 ahead); penlight 1.2, 11, 0.75 (174 on the axis at 1 square, 30 at 10); crafted flashlight 1.2, 11, 0.66; lighter 0.8, 5; disposable lighter 0.6, 5; lit candle 1.2, 5; lit hurricane lantern 1.5, 15; propane lantern
      2.0, 15; crafted electric lantern 1.5, 10 (the other lantern variants share the data of the first). The charge does not dim the light: charges 1.0 to 0.02 give one lobe, and 0 gives none. In a world whose clock is held (the oracle's
      held scenes) the charge does not fall (0.996 after 3,170 frames); **drain (free clock, runs lt-r15 at DayLength 27 and lt-r16 at DayLength 1, 3,170 frames a phase): a switched-on torch, flashlight, lantern or lighter loses its script's use amount once per 10 game minutes** (hand torch 0.006, long torch 0.007, angled flashlight 0.006, penlight 0.001, lighter 0.03125, propane and hurricane lanterns 0.007, crafted flashlight 0.008: 8 to 9 steps in the 85 game minutes of a DayLength-1 phase gave the drops 0.048, 0.056, 0.048, 0.009, 0.281, 0.063, 0.056, 0.072; at DayLength 27 the same phase is 1 game minute and nothing drops); **a lit candle burns by the frames, not the game clock** (0.252 and 0.276 in the two runs, about 8 x 10^-5 of its charge a frame, its script's 0.003 per 37 frames). The first measurement of this rule (lobe truncated by the window: the picture shows only squares in
      the window, 12 squares ahead facing east at the default zoom, `no reading` beyond) said 'range about 15, half angle 50 degrees'; the zoomed-out runs (zoom factor 2 and 2.5) show the whole lobe. Source: oracle (lt-r7, scenes
      `r_lt_tl`, `r_lt_tlf`, `r_lt_tlg`; checker section `heldlight`, model `held_light_strength` in `tests/oracle/render/model_light.py`).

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

Li21. **The ground light by the hour (default start, 9 July 1993).** The ground light of a day is the law of Li10 and Li11 applied to the climate numbers of the hour: ambient and night strength follow calendar-climate.md C4 (the ambient value equals the daylight strength, which is (1 - night strength) x about 0.86 in fair weather), the colour is the climate's exterior colour with its alpha (0.75 to 0.8), whose red, green and blue move through the day in straight pieces (on the traced day red rises from 0.54 at 7:00 to 0.74 at 21:30 and blue falls from 0.69 to 0.39; a cloudier day stays nearer a grey: the server probe `l1_clear` has red 0.44 to 0.70 and blue about 0.60 all day) and hold a night grey from about 23:50 to 4:30, **grey = 0.25 + 0.08 x the moon's float of the date** (0.25 new, 0.27, 0.29, 0.31 on the default start date's waning gibbous moon, 0.33 full; 663 of 801 night samples of the server probes `l1` equal it, and the other 138 equal it for the next day's moon, so the colour follows the date of the following midnight or the table of moon phases by date is a day out; the client reports the float in the sidecar camera, `moon`). Measured on the whole-day trace (run lt-day3, the doorway scene, an open lit square, DayLength 1,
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

Li22. **Darkness narrows the view (vision.md V16 to V16g; the mechanism is closed by the spec writer's rules, the oracle settled what was left open).** The darkness term is not a function of the light now: the game keeps one smoothed number S per session that moves a tenth of the way to the target `1 - brightness` at an update and
      does not move when it is within 0.1 of it (the dead band); the brightness is 0.299 R + 0.587 G + 0.114 B of the larger of the player's square and the square in front, each light as a fraction; outdoors the term is min(S, 1 - D) (D the daylight strength), indoors S; the printed reading is S - 0.0985 (V16e). This explains every number of the earlier
      version of this rule (the cap 0.9 - D is 1 - D less the rest value 0.0985; the plateaus at D = 0 and the values after a jump from bright light are runs of the dead band). The model `tests/oracle/render/cone_darkness_model.py` puts 391 of 392 phases of white light, grids, jumps and the two traits (7 runs) within a degree of the oracle's bracket (checker section `conemodel`;
      all 14 runs: 422 of 478). What the oracle added (details in vision.md, after V16g): **the update cadence is about one update in 7 frames (0.14 a frame; 4 frames at the start of a swing, 6 to 8 later), so a full swing of 21 updates takes 120 to 190 frames after the stored light of the square changes (run lt-r22, trace of the cone every 3 frames)**; the
      brightness weights 0.299, 0.587, 0.114 are confirmed by direct single-channel measurements (run lt-r20); Night Vision adds 36 x (1 - D) and Eagle Eyed 36 x D (runs lt-r21, lt-r20); the stale readings of two grids were reads cut short, not the square in front; scenes with placed objects are consistent with the dead band (their S is within 0.1 of the target). An implementer
      moves S once every 7 frames toward the target with the dead band. Source: oracle (lt-r1, lt-r5, lt-r6, lt-r8, lt-r14, lt-r17, lt-r20, lt-r21, lt-r22, lt-e9, lt-e11, lt-e16), spec writer for the rules; tools `cone_darkness.py`, `cone_darkness_model.py`, `cone_cadence.py`.
Li23. **Night Vision holds the ambient value up to 0.2 (exact).** With the trait the ground follows Li10 with `A = max(ambient, 0.2)`: in the 13 states of the grid (ambient 0 to 0.4, night 0 to 1; run lt-e12, scene `r_lt_vc_nv`) the ground
      reads 163 to 186 where the plain law gives 76 to 105 (ambient 0), 163 and 186 at ambient 0.1 and the plain law above ambient 0.2: 13 of 13 equal the law with the raised ambient. At the game's night (grey 0.31, alpha 0.8, ambient 0, night 1)
      the ground is 83 instead of 47 and the cone value 127.4 against 86.7 (lt-e9). This is the "ambient minimum" of the trait. The trait also widens the cone by 36 x (1 - D) (D the daylight strength; not the night strength: 27 of 30 phases against 5 of 30, run lt-r21, Li22). Eagle Eyed and no trait leave the ground at the plain law (26 of 26 states, lt-e11). Source: oracle.

**Machines**

Li24. **A generator replaces the grid.** In the doorway house at night with the grid power switched off the room light of Li17 is out (0 squares read the room colour, against 26 with the power on); with a generator started
      two squares beside the house the listing is back to the grid-on values on every square (346 of 346 equal). **Range:** a started generator powers a light switch when the distance between their squares is at most 20 squares: generators 15 to 20 squares east, 16 and 20 west and 18 and 20 north of the room light power it, 21 east does not;
      on the diagonal (14, 14) squares away powers it and (16, 16) (22.6 in a straight line) does not, so the distance is the straight-line one (run lt-r10, scenes `r_lt_gen3`, `r_lt_gen2`). A generator made by the script with no fuel or with condition 0 powered the light for 1.4 game hours of a free clock (run lt-r24, DayLength 1; fuel 100, 3, 0 and condition 0, five phases of 3,000 frames): a generator made on the client is not run down by the game's fuel use (that belongs to the server's generators); whether a real generator without fuel stops needs a generator made by the server's script, not done. The outdoor wall lamp of Li15 stayed on with the grid off in the same pictures (its peak square read 255, 200, 160
      in both), so its state does not follow the grid flag set by the script. Source: oracle (lt-e11, section generator).
Li25. **Vehicle lights (measured with a seated driver; the beam's shape is not closed).** A car boarded by the player (engine started, the player in the driver seat; the physics tooling's boarding) at night with the exterior colour black (the
      ground reads 0) lights, with the headlights on, a wide beam in front of it; with them off, with the engine running, it lights nothing. Measured on the street (runs vlights and vlights2: 5 car types, headed east, south, north and south-east,
      also driven at 6, 21 and 40 km/h, not compared with a lights-off state; scan 81 by 81 squares, none outside the picture): **the beam starts about 4.5 squares ahead of the car's position and its middle band (about 8 squares wide, +-4 of the axis) is full strength (255)
      from 6 to about 25 squares ahead; beyond that the middle falls in a straight line of about 19 bytes a square (240 at 26, 107 at 33, 0 near 38 to 39 squares), and the sides fall off from the band to nothing in a skirt that widens with the
      distance (at 22 squares ahead the strength is 255 at 5 squares to the side and 86 at 13; at 10 squares ahead 255 at 3 and 95 at 6)**; a second lobe from the other headlight shows as a double ridge; the beam turns with the car; for the five car types headed east it starts at 4.5 squares, is full strength from 5.4 to 6.4 squares to 22.4 to 24.6 and reaches 39.5 to 40.6
      squares (633 to 668 squares brighter than with the lights off); headed south, north and south-east on the same street it is shorter or narrower (356, 516, 403 squares; full strength to 28.0, 7.9 and 20.1 squares), the street's buildings and trees cutting it.
      The colour is
      (255, 182, 103) of 255 (green 0.714, blue 0.405 of the red where the red is below 1). The battery charge (0.5, 0.2, 0.05) changes nothing; breaking one front bulb (condition 0) removes that headlight's share only (239 squares change);
      breaking a rear bulb changes 4 squares beside the car's rear; **tail lights and the brake lights light no square** (the brake pedal held changes nothing), **the car interior (window) light lights no square**, and with the engine
      stopped the headlights light nothing (the earlier measure without a driver: a short beam of two squares at (251, 213, 187) is not what a driven car does). The cone-light law of Li18 (strength x (cos - dot) x (1 - (d/R)^2), and the same with
      a linear fall) with one or two lamps fits the beam to 29 to 32 bytes root mean square only: the street's buildings and trees cut it, the field runs (`vlights4`: a car on the empty field facing the field, 708 squares brighter than with the lights off, range 40 squares) fit better: the cone-light law of Li18 with a linear fall `K' x (cos - dot) x (1 - d/R)`, two lamps 0.7 square either side
      of the axis, 3.8 squares ahead of the car, dot 0.70, R 37, K' 3.3, reproduces them to 13.6 bytes root mean square (the same with the quadratic fall: 17.5), so the law has the shape of the held light but its constants and the ground under it are not fixed; the field's squares read a ground that is not 0 in the off state (4,300 lit squares), so only the squares brighter than the off state were used. Source: oracle (`tests/oracle/render/vehicle_lights.lua`, runs under `.local/motion/`, tools `vehicle_lightmap.py`, `vehicle_fit.py`).
Li28. **The fireplace object and a wall lamp at night (new).** A fireplace object with a fire in it (a script made it lit; run lt-r23 and lt-r25, scenes `r_lt_fpl`, `r_lt_fpl2`, at night, ground 32) is a plain source of Li8 with colour (255, 136, 90) and a radius that follows its fuel: 1 for 0 to 5, 2 at 10, 3 at 20, 4 at 30, 5 at 40, 8 at 60 and above (fuel 0 to 100). The wall lamp on the house at the west edge of the empty field (10627, 9311; a `lighting_outdoor_01` sprite, not a free-standing street lamp)
      did not change with the grid power off or with a generator beside it (0 of 361 lit squares differ); no free-standing street lamp was found, and the campfire object (a Lua-made object) was not made. Worn items change the cone value through their vision factor (vision.md V16), not the squares or the picture; not measured here. Source: oracle.


**What the server needs to know**

Li26. The light of a square is a function of the climate numbers the client holds, the sources on squares it has seen, the map and the player's traits; none of it is computed or stored by the server except the climate (the strengths and the colour
      with alpha, sent in the climate packet), the grid power state and the world clock. Where it feeds simulation: the cone value of V16 reads the brightness of the player's squares (Li22). **Zombie sight by light (measured, no effect found):** the sight
      trial of sim/client-rates Z7 (zombies on a ring at 3, 6, 10 and 15 squares, facing the player or turned 60 degrees, the sight option normal, 8 zombies per cell, 6 seconds, run `slight`) repeated in six light states: the natural day, bright (ambient 0.5),
      dusk (0.3), twilight (0.15), dark (ambient 0, night 1, black colour) and dark with the hand torch lit. At 3 squares 8 of 8 zombies in every cell had a target at once (0.0 s) in every state; at 6 and at 10 squares 6 to 8 of 8; at 15 squares 0 to 4 of 8
      (natural 6 of 16, bright 1 of 16, dusk 5 of 16, twilight 3 of 16, dark 3 of 16, dark with the torch 4 of 16, median notice time 0.0 to 4.7 s) with no trend with the light (the bright state is the lowest). The light the player stands in
      does not change the sight chance within this power (16 trials a state at 15 squares cannot exclude an effect of a few tenths); it acts through the cone of V16, not through a separate rule. A server that runs no client needs only the climate values and the cone terms, not the squares.
Li27. **Levels above 0 (partly measured).** On the flat-roof patio of the stock map (10628, 9385, level 1, open to the sky) the ground light of level 1 follows the law of Li10 (76, 163 and 249 at ambient 0, 0.2 and 0.4) like level 0; a plain lamp on level 1 lights
      level 1 squares (80 to 204 bytes round it) and **lights nothing on level 0 or on level 2**, and a lamp on level 2 lights nothing on levels 0 and 1; a lamp placed on level 0 under the patio was not seen to light anything (the squares there were not
      in the player's view). The stair tower of the stock map (12113, 1445; levels 0 to 3, open sides; run lt-r23, scenes `r_lt_up2_0`, `r_lt_up2_1`, the ground at ambient 0.4): outdoors the ground law holds on every level (249 at 0.4), squares under a floor above read the ground less one and two steps of 16 (233, 217) and the edge fractions of Li2 (124 a half, 166 two thirds), as the flow of Li19. Floors of closed upper rooms, windows between levels and the light of a room above a room are not measured (no house with a second floor was located).


## Open

Answered in the third pass (2026-11-06): R-torch (Li18: the law, colour, additive rule, hands, charge, variants; the drain per game time is in the notes), R-lightflow for daylight and for shut curtains (Li19: exact flow model), R-history (the moon's
float, Li10/Li21), the sandbox night darkness (Li10), generator range (Li24), zombie sight by light (Li26, no effect found), moon (Li21). Left:
R-darkness (Li22): closed by the spec writer's rules (vision.md V16b to V16g) and the oracle's checks; open only: the coloured-light phases of run lt-r6 (7 of 28, reads cut short or an unknown history), the history before the first phase of a run (lt-e12, lt-e9), and why the cadence slows during a swing (4 then 7 frames an update).
R-lightflow: the north-east room of the doorway house with every curtain and inner door shut keeps a gradient (17, 25, 33 beside 50, 66, 82) that the flow does not give; the lamp light behind walls (the
wall lamp of Li15 lights an irregular set of squares outside the house: squares in line of sight of the lamp in the sight test of vision.md stay dark, 35 of the 101 squares inside its radius disagree with that test); a lamp's light through a window (Li17's second indoor light).
R-vehiclelight: the beam's law (Li25), clean field runs pending analysis. R-generatorlight: other powered lights (a free-standing street lamp was not located, the campfire object was not made; a real generator without fuel needs a server-made generator). R-lightcolours: the climate colour (the exterior colour and its alpha)
by date, hour and weather stays a measured table: the night grey is a law (Li21, the moon), the rest follows the day's weather (random, calendar-climate.md C6) and the date; the table by month for the clear cycle is in the server probe `l1_clear`
(12 months, a day each in ten-minute steps; the colour at noon on the 14th, red/green/blue: January 0.35/0.39/0.42, February 0.43/0.47/0.46, March 0.48/0.54/0.49, April 0.43/0.45/0.45, May 0.51/0.54/0.56, June 0.30 grey (a fog day), July 0.52/0.55/0.59,
August 0.60/0.62/0.65, September 0.70/0.62/0.63, October 0.67/0.56/0.58, November 0.56/0.51/0.52, December 0.30 grey (a fog day)); it is **data, not a law**: no generator is claimed, the cloud tints of a weather period change it. R-fullbright remains as in Li5.
Not measured: floors of closed upper rooms and the light of a room above a room (Li27), the campfire object and the stove, a free-standing street lamp, split screen, worn items.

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
`getClimateMoon()` (its `getMoonFloat()` and `getCurrentMoonPhase()`), the held item's `setActivated`, `isEmittingLight`, `getLightStrength`, `getLightDistance`, `getTorchDot`, `isTorchCone`, `getCurrentUsesFloat`, `setCurrentUsesFloat`, the vehicle's `setHeadlightsOn`, `setWindowLightsOn`, `IsoDoor`/`IsoCurtain:ToggleDoorSilent()`, `IsoWorld:setHydroPowerOn(bool)`, the player's inventory `AddItem("Base.HandTorch")` with `setPrimaryHandItem` and `setActivated(true)`.

## Harness

`python3 tests/oracle/render/check_lighting.py` (model: `tests/oracle/render/model_light.py`, reader: `light_reader.py`). Third-pass sections: flow (no seen room square darker than the flood model: 544 and 750; equal 528 and 681, info), heldlight (5,659 and 6,495 squares), nightdark (66 of 66 within one byte, 63 exact), moon (info, 663 of 801). Sections and their last counts on this machine: lamps 18,224 of 18,224 squares and 119 of 119 edge squares; sweep 87 of 87;
colours 9 of 9; places 24 of 24; alpha 10 of 10; natural night 7 of 7; natural traces 601 of 601 (a whole day, a clear dusk, endless rain and endless snow; within 3 bytes of the law at the frame or the frame before; 356 exact); objects 5 of 5 light levels; weather 32 of 32; fire 225 of 225; wall lamp 21 of 21; room light 37 of 37; generator 346 of 346 squares and 2 of 2; Night Vision 13 of 13 and the plain law in 26 of 26 states (all 0 differ); informational counts for the season tint (99.7 to 100 percent of the pixels of seven pictures), cloud,
the torch lobe, daylight in rooms and the lamp's blocked squares. The scenes are made by `tools/oracle/screen_scenes/make_light_scenes.py` and run by `tools/oracle/screens.py` (commands and run ids in `tests/oracle/render/LIGHTING_NOTES.md`);
the server probes are `tests/oracle/sim/probes/l1` to `l5`. The first-pass harness (`r_light_dark` and its facings, the listing exact inside the cone and 0.05 at the edge, screenshots by `draw-order.md` Harness 3 over the mask of squares with
light 1) is unchanged.


## Notes and corrections of 2026-11-08 (spec writer; the whole-lighting research, `lighting-sky.md`, `lighting-grid.md`, `lighting-sources.md`, `lighting-draw.md`, `lighting-switches.md`, `vision-darkening.md`, `lighting-coverage.md`)

- Li10 and Li11 are the ground light written out: `lighting-sky.md` LS1 to LS3 give the law from the render numbers (ambient floor `base(NightDarkness) + 0.075 x moon x night`, the doubling, the colour factor); 138 of 138 climate rows of a whole-day trace agree to one byte. The "constant 0.1125 = 0.15 x moon float" of Li10 is `2 x 0.075 x moon`.
- Li11's "the colour's red reaches the squares as blue" is the byte order of the packed sky light (LS6). Li11's exact colour tests held the desaturation at 0; the desaturation of the climate colour (`desaturation x daylight strength`, LS2) is a second effect on the ground light, verified in five phases.
- **Correction of Li8:** "a plain source takes its colour as whole numbers per channel" is wrong: the engine receives `min(1, 2 x channel)` for every source and a radius held at 20 (LT2: colour 0.25 gives byte 127).
- Li6 / R-night: closed; the hour is set in a solo world by `setTimeOfDay` plus 600 updates (LS12). R-fullbright: `setAlwaysDayCheat` for a role with the climate-manager capability gives ambient 1 (LS5); unseen squares stay black.
- Li7: the lamps of a world start are all on; whether one shines depends on power around it (`lighting-switches.md` LS-S5); 16 of 408 lamps are on but dark. The room light state of Li17 is a per-room 25 percent draw (LS-S1).
- Li5 and `vision.md` V21 (b): the vision polygon (R-vispoly) **is drawn in a normal client**; with a visible player it darkens its shadow region to 0.922 of the picture (`vision-darkening.md` VD7). The earlier A/B test of the indoor scene saw 0 differing pixels because the hidden player's shadow fell on black unseen floor, where a 7.8 percent darkening of black is invisible.
- Li22: the cone's darkness term and `vision-darkening.md` VD6/VD11 agree; the always-day cheat sets the term to 0.
- The unexplained "history" of the squares (R-history) and the "seen squares fully lit by day" of V8 are the same fact as VD3: a seen square keeps its ground light day and night; nothing fades.
