# Questions for a lawyer (optional): licence of the Rust engine port

> Status 2026-11-08: superseded. The owner removed the per-directory Business Source License arrangement this list was written for; the cutover removed the directory LICENSE files, `tools/licence_dirs.tsv`, `tools/check_licences.py` and `crates1/`. The current state is in `docs/legal-notes.md` ("Licence of the Rust engine port"). Kept as a record; the open questions apply again only if the owner picks a licence for the published tree.

Prepared 2026-11-07. A lawyer is optional insurance, not a gate: the licence is the standard Business Source License 1.1, unmodified, with one sentence that only adds permission, so no custom terms
remain to be reviewed. These are questions and facts, not conclusions. Files: `crates1/core/LICENSE` (the same text is in `spikes/ecs-core/LICENSE`), `docs/legal-notes.md` ("Licence of the Rust
engine port"), `crates1/DIRECTORIES.md` (licence by directory and the README statement), `crates1/THIRD_PARTY_EXCLUSIONS.md`, `docs/plans/licence-todo.md`. Nothing is published.

**What is proposed.** A Rust port of the owner's own C++ engine (not yet released) under BUSL 1.1; the Additional Use Grant: "You may make production use of the Licensed Work to build, run, test, host
servers for, or develop mods and plugins for the Project Zomboid port project contained in this repository." The owner accepts that non-production forks, ports and experiments are allowed by the
standard text. The licence is attached by directory. The real engine is to be released later under Apache-2.0 OR MIT; the Change License is meant to match.

## Questions

1. **"Production use" is not defined in the official text.** The README statement explains it in plain words, as a non-binding explanation and not a licence term: running or shipping the port, or hosting a
   server of it, in any product or service other than this game. Is such an explanatory FAQ enough, or should the grant say more (without restricting: the licence's covenants allow only added permission)?
2. **Change License wording.** The official text asks for GPL 2.0 or later, or a compatible licence, and says the licensor "may specify additional Change Licenses without limitation". Is `Apache-2.0 OR MIT`
   accepted as written, or should the parameter list the two separately (Apache-2.0 is generally treated as compatible with GPL 3.0 but not GPL 2.0-only; MIT with both)? Does it make the owner's "will be released
   under Apache-2.0 OR MIT" statement binding?
3. **Change Date and "publicly available distribution".** The licence converts at the Change Date or at the fourth anniversary of the first publicly available distribution of a version, whichever is first. What counts as
   a public distribution for a repository that is private today, and how is a "version" defined for a repository with continuous commits?
4. **Contributions.** Whether to accept outside contributions; an inbound licence grant or contributor agreement to the licensor; whether the BUSL needs a statement on contributions.
5. **Ownership of the ported code.** The C++ engine's `NOTICE` says "Copyright 2026 eldritch engine contributors". Facts: its git history has one author name (under two addresses; names reported to the owner in
   chat), 86 commits; older copies of the engine exist outside that history. Is the owner the sole holder, and does a "contributors" notice matter? The Rust port is written with AI assistance: authorship and copyright
   questions for the port.
6. **The C++ project's own Apache-2.0 files.** Its repository carries Apache-2.0 files today. Effect on the Rust port (a derivative of code the owner may release under other terms), and that anyone who received the C++ code under
   Apache-2.0 may port it freely.
7. **Third-party parts.** lightyear and replicon (MIT or Apache-2.0; the C++ engine's notice waives attribution to its own authors but not the upstream's), and the vendored libraries. Can a port that is mostly derived from
   an MIT or Apache-2.0 upstream sit beside BUSL code if it keeps its own directory, licence and notices (the plan: yes, a third-party directory excluded from the Licensed Work)? The C++ store and scheduler include
   headers of Greg's Template Library, a profiler, an allocator and xsimd; the profiler and allocator directories are not named in the engine's `NOTICE` or `LICENSE-THIRD`. The Rust port copies none of these.
8. **Header and wording.** The official page no longer shows the licence's parameter block or copyright line (the LICENSE files carry a parameter block written from the licence's defined terms and no copyright line); the
   file header "source-available under BUSL-1.1 with the project grant" as the notice in each `.rs` file; "source-available", never "open source"; the README statement.
9. **Trademark and name.** "eldritch engine" as a name; use of "Business Source License" (the steward's trademark; its use depends on keeping the covenants); "Project Zomboid" is The Indie Stone's mark (`docs/legal-notes.md`).
10. **Other.** Export controls (cryptography appears in the net stack later), data protection for hosted servers, and the interplay with The Indie Stone's terms for the game itself (`docs/legal-notes.md`).
