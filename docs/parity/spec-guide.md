# Writing a behavioural spec

Specs are the only channel from spec writers to implementers. They describe what the game does, never how the
original's code is structured. Read [clean-room](../clean-room.md) first.

## Template

```
# <behaviour name>

Ledger id: <id>          Tier: exact | statistical | free
Pinned build: <from research-lock.json>

## Behaviour
What happens, in plain terms, from the point of view of a player or a Lua script.

## Inputs
What the behaviour depends on: settings, state, item or tile properties (named as they appear in the data
files), time, other entities.

## Outputs
What changes, and what a Lua script can observe.

## Rules
Numbered, testable statements. Each with its source: oracle run id, data file, or public document.

## Quirks

A rule that looks like a defect or an oddity of the original is written like any other rule, with one added line citing
its id in the single registry, [fixes](fixes.md) (`Q###`). Add the registry row when you find it (area, what the
original does, status, spec rule, test). Do not explain the quirk, the fix or its switch in the spec; the registry holds
that.

## Ranges and edge cases
Limits, zero, maximum, empty, simultaneous events, save and load.

## Randomness
Which outcomes are random, their distribution as measured by the oracle, and the measurement run id.

## Lua-visible API
Names and signatures only (class D). No bodies.

## Harness
Scenario and harness name that verify this.
```

## Review checklist

A spec passes only if:

1. It describes behaviour. It has no class, method or field names from the original's Java, no control-flow
   narration, no pseudocode, and no pasted code or comments.
2. Every number has a source: an oracle run that reproduces it, a data file, or public documentation. A value
   seen only in the original's source must be reproduced by an oracle before use.
3. Randomness is described as a distribution, not as a sequence of draws.
4. It names its `spec/PROVENANCE.md` entry, and the entry is complete.
5. An implementer could write the code without asking a spec writer a code-shaped question.

## Checking names

Run `python3 tools/spec_names.py --check` before committing a spec or doc. It reports game-code-style names in prose and sorts them: a name the shipped Lua can call (class D, from the generated surface list) is allowed, best inside the spec's "Lua-visible API" section; a name from the original's Java structure (class, member, file or package name) is a defect to reword into behaviour words; an unknown code-shaped word is listed for a decision. Names the data defines, our own names and reviewed exceptions go in `tools/spec_names_allow.txt` with a reason on the same line. `python3 tools/spec_names.py --show B` prints each occurrence, and the full report is written to `.local/reports/spec-names.md`.

Names that stay as they are, by owner decision (2026-11-05): names of the Lua-visible API (for example the classes and methods the shipped Lua calls), and the public JDK and Kahlua names that appear in observed error texts and class listings (`java.lang.*`, `se.krka.kahlua.*`, `*Exception`, `*Error`). Rewording them would make the docs wrong about what Lua parity needs and would add regressions, not remove structure. Everything else that names the original's internal classes or members is rewritten into behaviour words.

## Example of the style (illustrative; not a statement about the game)

Good: "A container refuses an item when the total weight after the item is added would exceed the container's
capacity. Capacity is read from the container's definition in the item scripts. Verified by oracle runs
cap_001 to cap_040."

Bad: "`ItemContainer.addItem` calls `hasRoomFor`, which loops over the items list and sums `getWeight`, then
compares with `capacity` using `<=`." This describes the original's structure and must be rewritten.
