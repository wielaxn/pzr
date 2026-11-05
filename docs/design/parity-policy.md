# Parity policy

Owner decisions, 2026-11-03. They apply to every area. The goal stays near 1:1 with the pinned build.

## Original bugs and quirks

Owner rule (2026-11-03): the core is built correctly so the original's accidents cannot occur in it; emergent quirks
are patches on top behind one switch each, with `faithful` and `clean` profiles. Details in
[fixes](../parity/fixes.md), "Architecture rule".

- **Side effects that players or mods rely on are kept.** Do not fix them. Record them in the spec as quirks.
- **Anything else may be fixed, but never silently.** Every quirk and fix lives in one registry, `docs/parity/fixes.md` (id `Q###`, what the
  original does, status kept, fixed or deviation, switch, spec rule, test), and each fix is its own switch.
- **One switch per fix, not one global switch.** Each fix is a separate cargo feature (compile time) and, where it
  makes sense, a settings key (run time), so a player can turn on exactly the faithful behaviour they want. Default:
  faithful for anything a player could notice or a mod could depend on; fixed for crashes and memory problems (for
  example a `require` cycle between mods is rejected with an error instead of a stack overflow).
- **The parity harness runs the faithful setting.** A fix has its own test for the fixed setting.
- Open quirks to decide and list: mod outfit spawn guids always taking the `game-` prefix, the `require` cycle crash,
  a fixing with no `Require` breaking every item's fix list, and the ones found later.

## Renderer bugs

The original's renderer has many bugs. We fix them too, under the same rules: each fix is its own switch
(`fix-<id>` cargo feature in `pz-render-vanilla`, plus a settings key where sensible), default off, so the default
render stays faithful and keeps the 90 percent floor. The fixed setting has its own screenshot test pair. Spec writers
list defects as they measure them in [fixes](../parity/fixes.md). A change that adds new visuals rather than correcting a
defect belongs to `pz-render-enhanced`.

## Languages

English is the parity reference (the oracle runs in English). Other languages are expected to follow from the
translation lookup rules. Where a rule is hard-coded per language in the original, specify it separately when found.

## Rendering faithfulness

The vanilla renderer must look the same as the stock client in nearly every scene. Target: at least 90 percent
similarity in nearly every screenshot pair, as a floor, not a goal; the aim is far higher. A systematic difference such
as being slightly brighter is a bug to fix, not a tolerance to accept. The harness author defines the metric and the
per-scene thresholds with `tools/imgdiff.py` (RMSE, SSIM, share of changed pixels) and records them with a reason;
thresholds are only ever tightened. Known stock-run artefacts (leftover unseen-square black, faded roofs from earlier
camera positions) are removed by rerunning scenes with fresh state, not by loosening.

## Unused or unresolved assets

If the original also leaves a name unresolved (for example texture names that match no file), do what the original does
and ignore it. Only chase it if a player could see the effect.

## Extra ideas live apart

New features that the original does not have (for example a spectator client attached to a running server) are
experimental, live in their own crates behind cargo features, never in the parity baseline, and are listed in
[extensions](../plans/extensions.md).
