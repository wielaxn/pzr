# Licence checklist for the Rust engine port (owner)

> Status 2026-11-08: superseded. The owner removed the per-directory Business Source License arrangement this list was written for; the cutover removed the directory LICENSE files, `tools/licence_dirs.tsv`, `tools/check_licences.py` and `crates1/`. The current state is in `docs/legal-notes.md` ("Licence of the Rust engine port"). Kept as a record; the open questions apply again only if the owner picks a licence for the published tree.

Status 2026-11-07. Not legal advice. Nothing is published or pushed until the owner asks. Background: `docs/legal-notes.md` ("Licence of the Rust engine port"); optional questions for a lawyer:
`docs/plans/licence-questions.md`; the rule "licence by directory": `crates1/DIRECTORIES.md`.

**Where the licence is.** `crates1/core/LICENSE` and `spikes/ecs-core/LICENSE`: the Business Source License 1.1, official text unmodified (compared by `tools/check_licences.py` with the stored copy
`tools/licence_texts/BUSL-1.1.txt`, fetched 2026-11-07 from https://mariadb.com/bsl11/), one Additional Use Grant that only adds permission, and four open parameters. Nothing in `crates1/` is offered
under Apache-2.0. Run `python3 tools/check_licences.py` (`--list` for the table) after every change.

**Decided (owner, 2026-11-07).** No restriction beyond the standard text: plain BUSL allows non-production forks, ports and experiments, and the owner accepts that. The grant is exactly: "You may make
production use of the Licensed Work to build, run, test, host servers for, or develop mods and plugins for the Project Zomboid port project contained in this repository." Licence by directory (no
per-file marker). A lawyer is optional insurance, because no custom terms remain.

## 1. Fill the parameters (open placeholders; exactly these four are in the LICENSE files today)

Fill each in both LICENSE files, then delete its line here (the checker fails when this list and the LICENSE files disagree).

1. `[OWNER TO FILL: licensor name]`: the copyright holder's name. No handle and no personal URL in any repository file (owner rule, 2026-11-07).
2. `[OWNER TO FILL: version of the Licensed Work]`: the version the licence text is attached to; a new version gets its own version line and Change Date (the licence applies separately to each version).
3. `[OWNER TO FILL: at most four years after the first public release of each version]`: the Change Date. The BUSL itself ends the limited phase at the fourth anniversary of a version's first
   publicly available distribution if the date is later, so four years is the cap.
4. `[OWNER TO FILL: Apache-2.0 or MIT, or both as 'Apache-2.0 OR MIT']`: the Change License. The official text allows several ("Licensor may specify additional Change Licenses without limitation") and asks for a licence compatible with GPL 2.0 or later.

## 2. Tasks and decisions still open

- [ ] Decide the Change Date (planned: the planned release of the real engine, or four years at most) and the Change License. The README promise "will be released later under Apache-2.0 OR MIT" is
  binding only through these two parameters.
- [ ] Contributor agreement: decide whether outside contributions are accepted at all; if yes, an inbound licence grant to the licensor. Until then take no outside code.
- [ ] Confirm that the owner is the sole copyright holder of the C++ engine code that was ported (the engine's git history shows one author name under two addresses; names in the chat report, none
  in files).
- [ ] The README statement for the engine port: written in `crates1/DIRECTORIES.md` (what it is, licence by directory, the production-use grant, "will be released later under Apache-2.0 OR MIT", a plain-words
  explanation of "production use" that is not a licence term). Decide whether it is published as a README of the repository or directory; it never says "open source".
- [ ] Third-party exclusions: none today (`crates1/THIRD_PARTY_EXCLUSIONS.md`). Before the networking plugin is ported, decide where lightyear- and replicon-derived code lives and add their notices.
- [ ] The header of the LICENSE files: the official page no longer shows the licence's own parameter block or copyright line, so the block was written from the licence's defined terms and no copyright
  line was added. Optional: add the steward's copyright and trademark line from another copy of the text.
- [ ] Before publication: fetch the official text again and compare with the stored copy, remove the DRAFT note at the top of each LICENSE file, add the licence texts of third-party parts, and decide
  whether `spikes/ecs-core` is published at all (it is throwaway; the plan is to delete it after the core replaces it).
- [ ] Optional: a lawyer reads the LICENSE files and the README statement (`docs/plans/licence-questions.md`).
