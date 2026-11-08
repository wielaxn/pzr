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
- Open quirks to decide and list: the `require` cycle crash, a fixing with no `Require` breaking every item's fix list, and the ones found later. (The mod outfit spawn prefix is decided: kept, no fix; see the compatibility rule below.)

## Everything that differs is tagged and listed (owner, 2026-11-07)

Fixes and quirks are not the only places where we differ from the original: an optimization, an implementation difference with an
observable effect (an edit applied once per tick, a different input rule) and an extension are differences too. Each has a registry
row (`Q###` in fixes, `D###` in [deviations](../parity/deviations.md)) and a one-line `pzr:` tag in the code, so that we can show exactly
where and why we differ. The rule and the tag grammar: [conventions](../dev/conventions.md), "Tags for non-vanilla changes"; the check:
`python3 tools/check_tags.py`. An optimization needs a proof of equal results, or it is a deviation.

## Compatibility rule: no fix may make content depend on it

Owner rule (2026-11-04). **The reason:** a player must be able to take a world, a save or a mod from this project back to the
original game and have it behave the same. If this project "fixed" something so that a mod or a piece of data works here but
not in the original, then anyone who wanted to play that mod in the original afterwards could not, and mod authors would
unknowingly write content that only works on this engine. A project that fragments the mod ecosystem is not a port of the game.

Consequences:

- **Only engine-level fixes that touch no content or data may exist.** Allowed: crashes and memory problems (for example a
  `require` cycle becoming an error, Q008), how things look (rendering, edges, stray pixels), and the project's own output
  (for example a saved file that the original would also load, Q046).
- **Never fixed, only kept (switchable only for being identical to the original):** anything a mod, a script, a recipe, a
  map, an item or a Lua call can observe or build on. This covers data quirks (for example the `game-` prefix on a mod outfit's
  spawn ids, Q090), loader rules (symlinked mod folders that crash the stock server, Q092, are not made to work), Lua bridge
  behaviour (overload choice, swallowed exceptions, Q071 to Q075) and gameplay rules that content can depend on.
- **Gameplay quirks that are bugs** (items, fluids, body rules, Q083 to Q089) are kept as the default and in `faithful`. Do
  not add a fixed setting that changes what content sees unless the owner approves that one case, with the reason recorded
  here. A setting that only the owner's own game uses (a quality-of-life difference in the player's own client, Q027) is
  allowed because it does not change what content can rely on.
- **Reading the registry:** a row whose "fix" would break this rule is `kept` with the reason "compatibility rule", and a
  row that was a candidate for such a fix is `dropped`.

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
