# Fixes to original behaviour

Policy: [parity policy](../design/parity-policy.md). The default build and the parity harnesses run the faithful
behaviour. Each fix below is its own switch (a cargo feature in the owning crate, plus a settings key where it makes
sense) and has its own test for the fixed setting. Nothing is fixed silently.

| Id | Area | What the original does | What the fix does | Switch | Spec rule | Status |
|---|---|---|---|---|---|---|
| (none implemented yet) | | | | | | |

## Candidate list (found, not yet decided or built)

Add a row when a spec writer or implementer sees a defect. Keep what players or mods rely on; list it under
"kept quirks" in the owning spec instead.

### Renderer (owner, 2026-11-03: the vanilla renderer has many bugs; fix them behind switches)

The faithful setting stays the parity target. The fixed setting is separate, so fixes never count against the 90
percent similarity floor, and the floor is never met by turning a fix on. Spec writers record visible defects found
while measuring (examples seen so far: roofs and walls left faded after the player moves away, unseen squares staying
black with lighting off, sprites one pixel off, sprites with no depth picture ordering badly, unexplained window alpha
targets). Each gets a row here with a screenshot pair (faithful, fixed) from the screenshot oracle and our offscreen
mode.

Where a fix changes pixels, it lives in `pz-render-vanilla` behind a feature named `fix-<id>`; a fix that adds new
visuals instead of correcting a defect belongs to `pz-render-enhanced`.

### Kept quirks (not fixed on purpose)

- Appearance (`pz-data` `appearance`, spec `clothing-outfits.md`, `hair-voice.md`), kept faithful and measured by the
  harness `data_appearance`: `m_SpawnWith` guids always get the `game-` prefix, also in a mod's outfit, so a mod item cannot
  spawn another mod item (O9); a mod hair style with no name replaces `Bald` (H7); voices merge by prefix, so a mod voice with
  a game prefix replaces the first game voice (V3); a guid written in a mod's outfit or table file is prefixed with the mod id
  when read, so a guid already written with the prefix is not found (G2); the `x_include` of the hair, beard, voice and
  decal group files is ignored (X8); an integer or boolean field that cannot be read is 0 or false, not its default (X4,
  X5). The one deviation: decal groups that name each other in a ring do not end in the original; the engine stops
  expanding at depth 32 (crash guard, no switch).
