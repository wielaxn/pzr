# The played character against what stands in front of it, standing and moving

Ledger ids: render.chardepth.moving.001, render.chardepth.moving.002          Tier: exact (picture equality between our two ways of drawing the body), free for the
agreement with the stock's rows (the limits of `render_char_depth`)
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)
Provenance: `spec/PROVENANCE.md`, entry "spec/render/char-fence-depth.md". Companions: [models-scene](models-scene.md) (MS6 to MS8: the body's depth), [draw-order](draw-order.md),
[cutaway](cutaway.md) (C5: when a fence in front of the player is cut to a stub), [window-pacing](window-pacing.md) (WP6 to WP8: held canvases while the camera moves).
Origin of the question: owner report of 2026-11-12, queue task FS1: "standing next to a fence at the same level the character is not seen through it; once it moves, it is seen
through the fence".

Each rule says how it is known: **measured** (a stock capture), **ours measured** (our client), **source** (class E read, or our own code read) or **earlier** (an existing
spec's measured rule).

## Behaviour

The stock draws the character's 3D body in every frame, from the state of that frame, between the sprites of the world: a body pixel is hidden by a sprite pixel that is nearer
to the camera, and shows where the sprite has no pixel (the gaps between the planks of a fence, the holes of a chain link). Nothing in this depends on whether the character
stands or moves, walks, runs or sneaks. A fence in front of the character covers the rows of the body it reaches and leaves the rest.

Our client draws the body in two ways. At rest (the camera and the character have stood still for 0.1 s) the body is part of the world picture and meets the sprites' depth like
the stock's. While the camera moves the body is left out of the held world picture and the window draws it over that picture at its place in the pass, **against a depth that
is cleared first**, so nothing of the world hides it: a fence, a wall or a tree in front of a walking character does not cover it, and the character shows whole in front of
everything. That is the owner's report. It is the registered difference D221, and it is the whole cause: the standing picture is right, the moving one is not.

## Rules

- **FD1 One depth rule in every state.** The body of the played character is tested against the world's sprites by the depth rule of MS6 to MS8 in every drawn frame, standing
  or moving. A sprite pixel that is nearer than the body pixel at the same screen pixel hides it; a screen pixel that carries no sprite pixel (alpha under the tile pass's
  threshold, [draw-order](draw-order.md)) shows the body. Source: class E for the body's depth constant (a function of the character's square and place only; the state of the character is not read: `ModelSlotRenderData`, paths in
  `.local/class-e-reads/object-collision-fence-2026-11-12.txt`); **measured** for the standing body at a fence (stock runs `chararound-3`, `-4`, `-2p`: 19 classes of object and fence, 173 places, 1,495
  bands, limits in `tools/parity/render_char_depth/limits.tsv`; for the real fence of the scenes `r_char_rm_fence_n_*` and `r_char_rm_fence_s_*` the body is hidden from the feet
  up to the fence's top edge when it stands 0.5 and 0.9 tile north of the fence, and shows through the gaps between the planks); **measured** for the walking body: see "Measured, moving" below.
- **FD2 The body is hidden only where a sprite is nearer.** For a character beside a fence the rows the fence covers are those of FD1 and no others: where the fence is behind the
  character (south and east of it in the stock's camera: the camera looks from the south-east) the whole body shows. A fence that the cut-away rule C5 cut to a stub
  does not hide the body above the stub (the stub keeps the depth picture of the full piece, MS7(b)). Earlier: MS7, C5.
- **FD3 The body of a moving character equals the body of a standing one at the same place.** Two frames of the same camera and the same character place and pose, one drawn while
  the character stands and one drawn while it moves (the window's pass over a held canvas), are the same picture pixel for pixel. Exact (the same pixels, the same depth, the
  same alpha and the same order). The body's feet, size and pose in the window's pass are those of MS1 to MS5 already (`body_at_show`); only its depth is wrong.
- **FD4 The depth the body meets in a pass is that of the canvas the pass shows.** A pass shows the newest held canvas that reaches its part, moved by whole pixels; the depth of
  that canvas's sprites (not of the last canvas the scene thread drew) is what the body meets, at the part's pixels. The body's own depth is that of its place in the pass
  (MS6, with the chunk reference of the canvas it is drawn over). The cut-away stubs, fades and light of a held canvas are those of its own camera (D220) and stay so.
- **FD5 What the difference may cost.** The window's per-pass drawing of the body and its pose blend (D236) are unchanged: the body's place, pose, outline and shadow in a pass
  are not changed by this rule; the pass costs the copy of the part's depth (a part is at most one window).

- **FD6 A faint sprite in front of the body is laid over it, standing or moving (added by the implementer of BODY-GHOST from the stock pictures and the owner's decision of 2026-11-12).** Where a sprite of the late pass (furniture, windows, curtains, fences) stands nearer than a body pixel and the sprite's pixel is neither opaque nor absent, the pixel shows the sprite blended over the body by the sprite's alpha, the same in every state. The shop rack that fades to 0.66 near the player (cutaway C14) therefore shows the legs through it, standing, walking, running, sprinting or tapping a key. **Measured** (stock): `.local/golden/player_motion/furn3-pics/shots/pic_rackbody_{stand,walk_e,run_e,sprint_e,tap_s}_*` and the sheet `.local/rackbody/rack_pairs.png`: the legs show through the rack in the ten pairs of the sheet (every gait). The stock's alpha of the rack during the fade (C16 gives 0.016 down and 0.112 up per frame at multiplier 0.8 for furniture) was not listed per frame. Ours holds this for late pixels with an alpha of at least 0.5 (the recorded cut `LATE_COVER_ALPHA`); a fainter pixel does not tint the body in the window's pass (deviation D221).

## Measured, standing (stock) and ours

The stock's pictures of the character beside the real fence at y = 9390 (low wooden fence pieces `fencing_01_120`, full height drawn, not cut: `r_char_rm_fence_n_a`, the player
hidden and visible at the same offsets, run `chararound-3`): at 0.5 tile north of the fence the body is hidden from the feet to the fence's upper edge (the legs show through the gaps
between the planks as thin vertical stripes of the trousers' colour), at 0.1 tile from the fence's far side the body shows whole down to the legs' lower third. Our canvas path
reproduces these rows (render_char_depth limits: `rm_fence_n_a` 0 bands more than half apart, mean 0.0497).

## Measured, moving

**Stock** (session `pmframes-20261112T111645Z-64a87b`, `.local/golden/player_motion/fs1-stock-a`; scenarios `fencebody_low_stand`, `fencebody_low_walk_e`, `fencebody_low_walk_w`, `fencebody_tall_stand`, `fencebody_tall_walk_e` of
`tools/parity/player_motion/scripts.py`, group `fencebody`, not in `all`; the world paused after updates 20, 40 and 60, a screenshot with the player and one with the player hidden; the stock with `-debug`,
lighting off). The character starts one square north of the low wooden fence at y = 9390 (the fence in front of it for the camera) and stands, or walks east or west along it. **In every moving frame the stock draws the
body as it draws the standing one: hidden from the knees (the lower legs behind the planks) down to the soles, the head, torso and arms above the fence's top edge, the legs showing through the gaps between planks as thin stripes.**
Body pixels of the pair's difference (the body and its shadow): standing 1,929; walking east 1,715, 1,283 and 1,735 at the three updates; walking west 2,306; for comparison the standing body of `chararound-3` with the fence behind it shows 3,200 to 4,442 pixels in the same kind of count, and with the fence in front 1,814 to 2,530. Against the tall
fence one square further east (x = 10706, where the stock cut it to a low stub, C5) the body is whole and shows 3,753 standing, 3,414 and 2,845 walking. No frame of any state shows the body in front of the fence
planks. (The weather of this session was fog; the pictures are hazy; the rule is not.)

**Ours** (`tests/oracle/render/fence_body_ours.py`, the release build of 2026-11-12 06:00, private display; scene copied from `r_char_rm_fence_n_a` with the player visible; pictures
`.local/golden/frames/fs1-ours-a/{stand,move,rest}.png`, `sheet.png`): **stand** and **rest** (the key let go, 1.5 s later): the body is hidden below the waist by the fence, as the stock's. **move** (the key held 0.30 s, the window closed with the key
still down, so the last frame is a frame of the motion): the whole body is drawn in front of the fence, the legs and the boots over the planks. This is the owner's report, reproduced. The same on the four older builds on disk
(`.local/scratch-z/pz-client-before` of 2026-11-11 21:36, `-z1`, `-z2`, `-final2`; pictures `.local/golden/frames/fs1-variants/`): the held-canvas passes with the body drawn by the window (D220, D221 of the window pacing, WP6 and WP7, 2026-11-10) are older
than every build kept, so this is **not** caused by D236 (the pose blend) or D237 (the moved canvas); builds from before D220 are not on disk (unverified that nothing earlier showed it). The stepped script mode (`pzr script --step-to`, used by `frames.py` and
`tests/oracle/render/fence_body_ab.py`) draws the same picture a frame after an update and 40 frames later (0 of 1,501 and 0 of 1,805 body pixels differ): it never takes the window's body pass, so a paused frame cannot show the difference;
only the live `play` window does.

## Cause (ours, from the code, confirmed by the pictures)

The window's pass over a held canvas draws the played character's body after clearing the depth it will meet (`window_part.rs`, `lay_bodies`: the canvas's own depth is cleared "so nothing of the canvas hides them", tag `pzr:dev D221`); the canvas leaves the body out
while the camera or the character moved in the last 0.1 s (`REST_AFTER_MOTION`, fitted by hand) and takes it in again at rest. The canvas's depth buffer belongs to the scene thread (one per canvas size, kept for the next canvas), so the window's pass cannot read it; D221 says the difference is lifted when a depth
picture is kept per canvas.

## Differences from the stock (ours)

- D221 (registered, active): narrowed by FS1-IMPL (the depth) and BODY-GHOST (the faint late sprites laid over the body); what is left is listed in its row.

## Harness

`tools/parity/render_char_depth` (stock goldens `chararound-3`, `-4`, `-2p`): extended by the task FS1-IMPL with a second set of pictures made through the window's pass over a held
canvas (the body left out of the canvas, drawn by the part pass), compared (a) pixel for pixel with the first set (FD3) and (b) with the stock's rows under the existing limits.
`tests/oracle/render/check_fence_body.py` does (a).
