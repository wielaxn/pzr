# Versioning

## Pinned build

The project targets exactly one game build until it works. The pin lives in `research-lock.json` at the
repository root: Steam app id and build id, the game's version constant, and the SHA-256 and size of
`projectzomboid.jar`. Oracle runs, golden outputs and specs record the build they were made against.

Nothing is ported to a newer build until the engine runs the pinned one. Do not update the install while work
on the pin is in progress; Steam updates can be paused or the build held back in the Steam beta settings.

## Porting to a new build

Compare behaviour, not source:

1. Update the stock oracle install and record the new pin.
2. Rerun all data and format harnesses first. Differences point at changed data files and formats.
3. Rerun oracle scenarios and compare the new golden outputs with the old ones. Differences point at changed
   behaviour.
4. Diff the shipped data and Lua files between builds as text. This is reading the game's data, not decompiled
   code.
5. Spec writers update specs for changed behaviour. Implementers update the engine from the specs.
6. Do not diff decompiled sources to find changes. Use oracle differences, then read class E only where an
   oracle difference needs explaining, and log it.

## The game's own version

The game reports its version in its sources and logs; the pin records the value we saw. Treat the Steam build
id as the authority for "which build", because the jar can be unchanged between small updates.
