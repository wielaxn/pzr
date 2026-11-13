# Clean-room process

Status: private project. Nothing here is published. The owner asks The Indie Stone (TIS) for permission before
any part of this project is made public (source, binaries, screenshots of the game running, anything). The
trigger for asking is not "release ready". It is the point where the project looks good enough that it should be
publicised or released to the public: when the owner starts to think about showing it. Ask then, before any
public step. Until then this document exists so that the work stays defensible, and so that asking later is
possible with a clean provenance record.

This is a working process, not legal advice. Project Zomboid's own licence (`license/PZLicense.txt` in the
install) forbids decompiling the game and building derivative works from decompiled source without TIS's
permission. Copyright protects expression (code, art, sound), not game rules or observable behaviour.

Owner decision, 2026-11-03: referencing the original's source (decompiled Java and the shipped Lua) is allowed,
and clean-room is preferred where it is practical. The project therefore has two tracks (below). Work that
used the source directly is marked and kept separable, so it can be replaced by clean work if TIS's answer
before any release requires it.

## Pinned build

The project targets exactly one game build, recorded in `research-lock.json` : game version string,
SHA-256 of `projectzomboid.jar`, and the list of data files read. Nothing is ported forward until the project
works on the pinned build. A later version port compares oracle outputs and shipped data files between builds.
It never compares decompiled sources.

## Source classes

| Class | What | Who may use it |
|---|---|---|
| A. Runtime inputs | The user's own install: scripts (`media/scripts`), tile definitions, maps, models, textures, sounds, and the shipped Lua (`media/lua`), which the Lua runtime executes unmodified. | The program reads and runs them. They are never copied into the repository. |
| B. Observations | Output of the real game run as an oracle: golden JSON, recordings, measurements. | Everyone. Stored under `.local/golden/`, gitignored. |
| C. Public documentation | TIS's published pages, official API docs, wiki pages, community format descriptions. | Everyone. Cite the URL in the provenance log. |
| D. Lua API surface | The engine functions and classes that the shipped Lua and mods call: names, argument shapes, return shapes. This is the interface the Rust engine must provide. Produced from Lua call sites and from the exposed-API lists. | Everyone, as lists of names and signatures. Behaviour behind a name goes through a spec, not through this list. Do not copy Lua function bodies into specs. |
| E. Decompiled game source (`../pzr-reference/pz/current/`, outside this repository) | Output of a decompiler over `projectzomboid.jar`. | Spec writers, and Track P authors. Not Track C implementers. |
| F. Other projects | Horizon: process and tooling. PZ_Optimization: its `src/overrides/` is decompiled game code with edits, so it is class E. Its `docs/findings-*.md`, `harness/` and `openspec/` are measurements and ideas, but name game classes, so Track C implementers do not read them. | Horizon: read for ideas, check licence before copying (see its `CONTRIBUTING.md`). PZ_Optimization and PZO-Launcher: reference only, spec writers and Track P authors read them, nothing is copied (owner decision, 2026-11-03); its `src/overrides/` contain the original's decompiled code, which stays class E (see the performance doc). Other third-party mods or launchers: check licence first, and prefer reference only. |

The licence's ban on decompiling is a contract matter, separate from copyright, and applies to both tracks.
Both tracks rely on the provenance records being real and complete.

## Tracks

Every piece of work is on one track, recorded in its ledger row (`origin` column) and provenance entry.

**Track C (clean).** Written from a spec, oracle outputs and public documentation by someone who has not read the
original's source for that behaviour. This is the classical two-sided method: a spec writer reads the original
and writes a prose spec, and a separate implementer builds from the spec only. Use it by default where an oracle
run can answer the question cheaply, for protocol and format work where observation is enough, and wherever the
owner asks for it.

**Track P (ported, with the source as a reference).** Written with the original's source open (decompiled Java
or shipped Lua), up to and including a direct translation. Allowed when the owner chooses it. Typical cases:
gameplay logic ported from the built-in Lua into Rust, and Java-implemented rules where a spec round trip is not
worth the effort. Rules:

1. Mark `origin: ported` in the ledger row and in `spec/PROVENANCE.md`, with the source file paths used (paths
   only, never the text).
2. Keep it separable: a Track P piece lives in its own module or crate, behind an interface the clean code
   uses, so it can be replaced without touching its callers.
3. Do not copy comments or text from the source. Verify with the same harnesses as everything else.
4. Where the piece replaces shipped Lua behaviour, it sits behind a toggle and is checked against the shipped Lua
   itself running in our Lua runtime ([lua](design/lua.md)).

**Release gate.** Before anything is made public (and the owner asks TIS as soon as the project looks good enough to publicise, not only when it is release ready), each Track P piece needs TIS's permission or must be rewritten
on Track C. Nothing about Track P changes the rule that game files are never committed.

A spec still gets written for Track C work (spec rules below). Track P work needs no spec, but its ledger row
still needs a harness.

## Roles

One session or person holds one role at a time and declares its track. A session that has read the original's
source (class E, or shipped-Lua behaviour code) for a piece of work is on Track P for that piece. It must not
write Track C code for the same behaviour; hand that to a fresh session.

- **Spec writer / observer.** Runs the real game as an oracle, reads classes A, B, C, D, and E. Writes
  behavioural specs in `spec/` and the harness scenarios, and records golden outputs. Does not write
  Track C engine code.
- **Track C implementer.** Reads `spec/`, class B outputs, class C, and class D lists. Writes the Rust code in
  `crates/`. When a rule is unclear, writes a behaviour question in `spec/QUESTIONS.md` and waits for a spec
  writer. The question describes what should happen, never how the original does it. Does not open class E or
  shipped-Lua behaviour code for that behaviour, and does not ask a spec writer for code-shaped answers.
- **Track P author.** May read class E and shipped Lua while writing. Marks the work as ported (rules above).
- **Auditor.** Reviews specs before a Track C implementer uses them, and reviews provenance and similarity reports
  before any publication. Can be the owner.

## Spec rules

A spec file passes review only if it:

1. States behaviour, not structure: no class names, method names, field names, call graphs, control-flow
   descriptions or pseudocode taken from class E. Names and signatures of the Lua-visible API (class D) are
   allowed because they are the interface the engine must keep.
2. Contains no pasted code or comments from class E.
3. Gives every numeric constant a source: an oracle run that reproduces it (class B), a data file (class A), or
   public documentation (class C). A constant seen only in class E must be reproduced by an oracle before it is
   used.
4. Names its provenance entry (below).

## Provenance log

`spec/PROVENANCE.md` has one entry per spec file:

```
spec/zombie-hearing.md
  sources: oracle run zombie_hearing_001 (.local/golden/...), wiki page <url>, Lua API list d-0042
  class E read: no
```

When class E was read, say so (`class E read: yes`) and which question it answered. Say whether an oracle run
confirmed the result. Do not record the code itself. An entry with `class E read: yes` and no oracle
confirmation gets extra review.

## Oracle and parity

The real game runs headless as the oracle (dedicated server plus a scenario mod written in Lua). The Rust simulation runs the
same scenario. Compare state snapshots at tick boundaries.

- Parity is statistical where the game is random: run N seeds on each side and compare distributions. Do not
  require identical random-number order. Matching draw order is only possible by reading the original code,
  and the test would pin the implementation to it.
- Deterministic quantities (data tables, parse results, geometry, fixed-rule outcomes) are compared exactly.
- Every oracle run has validity checks (the scenario started, the world loaded, no visual or counter artifacts).
  A failed check discards the run. This follows the lesson recorded in the PZ_Optimization notes.
- Golden outputs stay local. Do not commit them.

## Similarity gate (to build)

`tools/similarity_check` fingerprints the local shipped-Lua and class E (decompiled Java) corpora (token shingles, identifiers,
numeric sequences) and fails the commit hook when `crates/` or `spec/` contains a near match. It runs on
every commit and before any publication. It reads the corpora locally and stores only hashes.

## Workspace rules

- The decompiled tree lives outside this repository, in the sibling workspace `../pzr-reference/`, together
  with a symlink to PZ_Optimization's `src/overrides/` (also class E). It is not read-denied: the owner dropped
  the deny rules on 2026-11-03. Separation between Track C and Track P work is by session discipline and the
  provenance records, not by file permissions, so declare your track at the start of a session.
- Game files, decompiled source, prepared resources and golden outputs live under `.local/` or outside the repo,
  and a pre-commit check rejects them (model: Horizon's `tools/check_public_tree.py`).
- Runs use scratch directories for the game's user data, never the real `~/Zomboid`.

## Before anything goes public

1. Ask TIS in writing for permission and wait for the answer. This step starts when the project looks good
   enough to publicise, not when it is release ready, so the answer arrives before any public step is planned.
2. Run the similarity gate over the full tree and history.
3. Audit `spec/PROVENANCE.md` and the ledger: every Track P piece has TIS's permission or has been rewritten on
   Track C; every `class E read: yes` entry without oracle confirmation has a recorded justification.
4. Confirm no game asset, Lua file, decompiled text or golden output is in the tree or history.
   Audit the measured tables under `spec/data/` (`fluid-colors.tsv`, `item-tag-hashes.tsv`, `perks.tsv`, and the larger `item-oncreate-tables.tsv`: about 4,000 rows of the engine's item-creation tables, read from class E and confirmed by oracle draws) and the
   class names the item probe prints: they are small oracle-measured facts that the engine needs as constants
   (kept in the repository by owner-delegated decision, 2026-11-03), but they are game-derived data, so decide
   again, with TIS's answer in hand, whether they stay, are regenerated from the user's install at build time, or
   are removed.
5. Confirm third-party code carries its licence and an entry in a notices file.


## Research grain and assumptions (owner, 2026-11-04)

Specs state facts about the pinned build. Knowledge from memory, wikis, older builds or other projects is only a pointer until
checked: measure with the oracle, read the pinned install's data, and, as a spec writer or Track P author, read the pinned
decompiled source (class E) to find the actual rule. Research in small questions with one recorded answer and one source each;
mark a rule `unconfirmed` when its provenance is only a belief. See `docs/plans/agent-queue.md`, "Research rules for every future
agent".
