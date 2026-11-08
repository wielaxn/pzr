# Legal notes

Working notes on how this project reads The Indie Stone's terms. **Not legal advice.** Neither the owner nor the assistant is a
lawyer. The owner asks The Indie Stone for permission before anything is made public ([docs/clean-room.md](clean-room.md),
"Before anything goes public"); these notes are for that conversation and for deciding what to say publicly, and they do not replace
it.

Sources: the [Terms and Conditions](https://projectzomboid.com/blog/support/terms-conditions/) and the
[Modding Policy](https://projectzomboid.com/blog/modding-policy/) (the owner pasted the Terms on 2026-11-04; the owner pasted the Modding Policy on 2026-11-04; its relevant rules are in the section "Modding Policy" below). The Terms can change; record the
date you read them.

## What the project does and does not do

- It distributes **only its own code, written from specs and oracle measurements**. It contains no Project Zomboid code, art, sound,
  maps, scripts or Lua, and releases never will ([clean-room](clean-room.md), `cargo xtask check-tree`).
- Users bring **their own legitimate copy** of the game. The port reads its files in place and builds local caches; nothing is
  copied elsewhere or downloaded.
- It is not a copy of the game: the game's own Lua runs on the port, which is an engine replacement, and the project is closer to
  an engine mod than to a redistribution.

## The clauses that matter, and our reading

| Clause | Text, in short | Our reading | Risk |
|---|---|---|---|
| 2.1 | You may change or distribute the base files or contents however you like, provided the changes do not result in you making Project Zomboid available to play or download (this includes making it available open source), or are for cheating, unauthorised hacking, exploits, griefing, or are malicious or illegal | We distribute no base files and no game content, only a separate program that needs the user's own copy; it plays no game without it. The open-source part is original code. | **Real grey area**: a complete reimplementation that can play the game could be read as "making Project Zomboid available to play", even without its files. This is the main reason to ask permission first |
| 3.1 | No modifying base files or hacking the Services to include malicious code | We modify nothing: the port is a separate executable and never edits the user's files | Low |
| 3.2 | No distributing Project Zomboid yourself or hosting its download | We never host or ship the game; the README says to get it from Steam or GOG | Low |
| 3.3 | No hacks or cheats (unless the Modding Policy permits) | Anti-cheat behaviour of the original (server-side checks) must be kept, not weakened; fixes that remove cheats are fine; features that add cheats would not be | Medium: keep server authority behaviours unless a fix is on a documented switch |
| 2.2 | Using the game's art, music or other assets for creative purposes is allowed if non-commercial, related to promoting the game, and credits TIS with set wording | The port uses no assets itself; users' own files stay on their machine. If screenshots or the README ever show game assets, add the wording from 2.2 near them | Low, but screenshots in the README are game art: needs the 2.2 wording |
| 2.3 | Third-party content used with the game needs its own licences | Dependencies keep their licences in `THIRD_PARTY_NOTICES.md` | Low |
| 2.6 | Mods are permitted if they follow the Modding Policy | The port may be treated as an engine replacement or as a mod; the Modding Policy has now been read (section below): it defines a mod broadly ("modifications of Project Zomboid (or part of it) and/or new content or tools made for it ... whether standalone or integrated"), so the port may fall under it. Its 2.2.1 and 2.2.3 are the two rules that touch the project directly | Medium: depends on whether TIS treats the port as a mod or as something outside it |
| 1.4 | Purchases apply to PC, Mac and Linux desktop versions of the current game only, not ports | Using the user's desktop copy on those platforms is within a purchase; running on consoles or phones (the far-future platform idea) is outside what a purchase covers and needs permission | Medium for the platforms plan |
| golden rule | Do what you want if it promotes the game or TIS, and is **non-commercial** (not for your own profit unless approved) or malicious | The project is free. MIT lets third parties sell copies of the port's code; that is in tension with "non-commercial". Consider asking TIS about commercial reuse of the port, or a licence note | Medium |
| 4.2 | Server owners may not charge for items, mods or gameplay exclusive to their server | Applies to people running servers on the port as for the original; mention in the hosting docs | Low |

## Other law, briefly

- **Copyright:** copyright does not protect functionality; a clean-room reimplementation written from specs is the usual way to
  reproduce behaviour without copying code. The specs here were written by people who read the decompiled source (class E), in their
  own words, without copied code, comments, class or method names. The audit of measured tables and constants before release exists
  for this reason ([clean-room](clean-room.md)).
- **Reverse engineering:** the licence's rule on decompiling is a contract matter, separate from copyright, and applies to both
  tracks ([clean-room](clean-room.md)). The Terms text above does not mention decompiling. The end user licence text that ships in the install (`license/PZLicense.txt`, 613 bytes, read 2026-11-04) does: it forbids, without TIS's permission, reverse engineering, decompiling, decoding, decrypting or disassembling the Software, deriving source code from it, and modifying or creating derivative works "using decompiled source code"; and copying, distributing or granting third parties access to the Software. The owner's decision of 2026-11-03 to let spec writers and Track P read decompiled source was taken knowing a licence like this exists ([clean-room](clean-room.md), top); the text is now on record. It is the first thing to put to TIS in the permission request (before any release, not only before going public) and it is why class E is kept out of this repository, out of Track C code and out of public text.
  Read it before release and record the answer here.
- **Trademark and naming:** do not use the Project Zomboid logo or name in a way that suggests the port is official. The working
  title is `pzr`. Pick the final name with this in mind and keep the README's disclaimer.

## Before going public: to do

1. Read the Modding Policy and the game's end user licence; add the relevant rules to the table above.
2. Ask The Indie Stone ([info@theindiestone.com](mailto:info@theindiestone.com), as the Terms say) whether a clean-room reimplementation
   under MIT is acceptable, and about clause 2.1, the non-commercial golden rule, and any use of screenshots. Keep the reply in the
   private notes.
3. Run the release checklist in [clean-room](clean-room.md), including the audit of specs and tables for derived text.
4. Decide the licence statement for commercial reuse of the port, in light of their reply.

## FMOD (2026-11-04)

Question: may the port load the FMOD libraries from the user's own Project Zomboid install at run time, through its own function declarations,
and play the game's sound banks with them? Design that depends on the answer: [audio](design/audio.md). **Not legal advice.** Neither
the owner nor the assistant is a lawyer; this records what the texts we could read say.

**What was read.** In the install's `license/` folder: `FMOD.txt` (162 bytes), `fmodintegration - 3rd Party.txt` (19 KB), `PZLicense.txt`
(613 bytes), `Project Zomboid.txt` (the Terms, last updated 6 October 2022) and `README.txt`. A public copy of FMOD's end user licence
agreement, as mirrored by a third party (`build.lwjgl.org/stable/bin/lwjgl-fmod/fmod_license.txt`, FMOD Studio era, undated; **not the current
text**). The pages `fmod.com/licensing`, `/legal` and `/attribution` are script-rendered and returned nothing to our fetch tools, so the
current FMOD terms were **not read**; the figures below that come from press and search summaries are pointers, not answers.

**What the installed texts contain.**
- `FMOD.txt` is only the credit text: "FMOD Studio, copyright Firelight Technologies Pty, Ltd., 2012-2015. Audio engine : FMOD Studio by
  Firelight Technologies". It grants and forbids nothing. The year range is old (the libraries in the install are FMOD 2.03.09).
- `fmodintegration - 3rd Party.txt` lists third-party source (audio processing code of a voice-chat stack: public domain items, MIT,
  Boost, a notice-retaining university licence, a Microsoft sample licence limited to Windows) that is **inside the game's own bridge library**,
  not inside FMOD. We do not load or ship that library, so none of those notices bind us.
- `PZLicense.txt` forbids, without TIS's permission: reverse engineering, decompiling, **decoding**, decrypting or disassembling the Software,
  or deriving source code from it; modifying or creating derivative works using decompiled source; copying (beyond one backup),
  distributing, publicly displaying or otherwise exploiting it; and giving a third party access to it. The FMOD libraries and the banks are
  part of the install, so these apply to them.
- The Terms are as in the table above (clauses 1.4 desktop only, 2.1, 3.1, 3.2).

**What the (older, third-party-mirrored) FMOD EULA says**, in short: the Studio authoring tool is free for any use but may not be
redistributed; the Studio **engine** is licensed to the licensee for personal (hobby), educational or non-commercial use if (i) it is
integrated and redistributed in a software application only, (ii) it is **not distributed as part of a game engine or tool set**,
(iii) it is not used in a commercial enterprise, (iv) non-commercial use involves no monetisation, sponsorship or promotion, (v) the
product carries the credit; commercial use or anything else needs a separate licence; **every product needs an in-game credit line
that includes the words "FMOD Studio" and "Firelight Technologies Pty Ltd"**. Press and search summaries of the current licensing (not read at
the source): free for commercial use under a yearly revenue ceiling (about 200,000 USD) with a development-budget ceiling (about 500,000 USD),
credit required, a separate licence per shipped title. **Verify all of it at the source before relying on it.**

### What the texts permit and forbid, by case

| Case | What the texts we read permit | What they forbid or leave open | Risk |
|---|---|---|---|
| **(a) We load the user's installed copy at run time through our own declarations, ship nothing of FMOD** | Nothing forbids calling a library on the user's own machine from another program; the Terms and `PZLicense.txt` restrict copying, distribution and reverse engineering, and running an executable against files the user already has is none of them. Our declarations come from FMOD's public API reference and from checking symbol names with `nm -D` (the dynamic symbol table, an interface list); no library was disassembled and no header copied. | The installed texts grant **us** nothing: FMOD's licence is between FMOD and the licensee (TIS) for TIS's product. Whether our program counts as a separate "product" that uses the FMOD engine and so needs its own FMOD licence and credit is **open**, and the "not part of a game engine or tool set" clause of the older EULA copy reads awkwardly against an engine. The client being a different executable from the game is what makes this a question at all. | Medium. Same shape as loading the user's `libsteam_api.so`. Resolved only by asking |
| **(b) We ship our own FMOD** (a build from FMOD's download page, bundled with releases or put on other platforms) | Possible only under an FMOD licence for our product. The older EULA copy allows redistributing the engine inside a licensed product for non-commercial use with the credit line; the current free tiers (press summaries) would cover a free hobby project. | Needs: registering with FMOD, accepting its current EULA, the credit line (and logo if the attribution page asks, unread), not redistributing the SDK, the engine-or-tool-set clause (we are an engine), console and mobile platforms need their own FMOD agreements, and **MIT-licensed source cannot include FMOD binaries**. Our release rule "nothing from the game ships" is not broken (FMOD is not the game's), but a second vendor's licence enters the release checklist. | Medium to high until FMOD answers; low effort afterwards. Not needed for the baseline |
| **(c) Reading the bank files without FMOD** | Nothing. FMOD publishes its API, not the `.bank` container or the event data; there is no public document to build on. | It would need reverse engineering a proprietary format, which this project's rules forbid for the closed native libraries and which `PZLicense.txt` clause (a) ("decode") forbids for the game's data without TIS's permission; FMOD's current EULA probably forbids it for its formats (unread). It would also mean rebuilding Studio's event runtime (timelines, automation, random containers, snapshots, ducking, reverb) for 4,620 events. | High, and not worth it. Recommendation: never, unless TIS or FMOD agree |
| **(d) Attribution an FMOD-using product needs** | The older EULA copy: an in-game credit line with the words "FMOD Studio" and "Firelight Technologies Pty Ltd"; the installed `FMOD.txt` shows TIS's wording "FMOD Studio by Firelight Technologies". | The current attribution page (logo rules, placement) was **not read**. | Low. Do it regardless of the answer: the client's credits/About and the README show "FMOD Studio by Firelight Technologies Pty Ltd" and `THIRD_PARTY_NOTICES.md` records that FMOD is not distributed but used from the install |

### Further points

- The libraries in the install are the game's, under TIS's agreement with FMOD; if TIS's agreement limits use to the game, a different
  executable calling them is outside it. This is the same position as the Steam library and the reason the plan (design section 8) has a fallback.
- Terms clause 1.4 (desktop only): a console or phone build is outside what a purchase covers, and FMOD's console builds need platform agreements;
  nothing in this section changes `platforms.md`.
- Bank files are the game's assets (about 1.4 GB). We never copy them; the loader reads them in place.
- `cargo xtask check-tree` must keep rejecting `.bank`, `.fsb` and FMOD binaries from the repository. The probe's outputs stay in `.local/golden/audio/`.

### Questions to ask

**FMOD (Firelight Technologies; their licensing contact on fmod.com):**
1. We are a free, private, non-commercial engine reimplementation. May our program call the FMOD libraries that a user already has installed with a
   game, through our own declarations, without shipping them? Do we need our own licence for that, and which tier?
2. Does the "not distributed as part of a game engine or tool set" condition apply to a program like ours? If yes, is there a licence that fits?
3. If we ship our own FMOD runtime with a free release: which tier, what credit and logo, what for Android, Windows on ARM, consoles?
4. Are banks built with FMOD Studio 2.03 loadable by runtimes of other platforms and later 2.03 patches?
5. Is there any statement on third-party tools reading `.bank` data without the runtime (we do not plan to; we want to be sure it is not
   permitted by anything else)?

**The Indie Stone:**
1. May a program other than the game run the FMOD libraries and sound banks of a user's install? (The Terms say nothing; the game's licence
   forbids copying and decoding.)
2. Does TIS's agreement with FMOD allow it, or would TIS want to ask FMOD?
3. May we show the FMOD credit in our client the way the game does?

### Decision record (assistant, 2026-11-04; the owner may overrule)

Go on with run-time loading of the installed copy (case (a)): it adds no distribution, it follows the Steam-library pattern the plan already uses, and
it can be turned off by one setting. Do not ship FMOD and do not read banks. Put the two question lists above into the first letter to
TIS (with the clause 2.1 question) and send the FMOD one when the owner decides to register the project with FMOD; until then everything
stays private as before. No FMOD file, header, bank or probe output is committed.

## Modding Policy (pasted by the owner 2026-11-04; the policy says it is read alongside the Terms, Valve's Mod Content Usage Policy and the Steam Subscriber Agreement, and may change)

Rules that touch this project:

- **Scope (opening paragraph).** "Mods" means modifications of Project Zomboid or part of it, and new content or tools made for it, standalone or integrated. An engine that runs the game's data could be read as a "tool made for it" or as outside the word altogether; not decided.
- **2.2 Mod content.** "You are allowed to edit Project Zomboid in any way you want, provided that you do not: 2.2.1 edit it in such a way that it ... removes the login system, or enables people to play Project Zomboid (or parts of it) without purchasing" (also covers unreleased content and versions); 2.2.2 objectionable content; **2.2.3 call or make your mod appear to be "Official"**. Our stance fits 2.2.1 (a legitimate purchased copy is required; nothing of the game is shipped) and 2.2.3 (the README and every public text say it is unofficial and not approved). The login system: the port speaks the original protocol and does not remove or replace any account check (keep it that way: anti-cheat and the Steam-ticket path of the original are kept or not reproduced, never bypassed; see Q077 and `spec/protocol/anti-cheat.md`).
- **2.4 Commercialisation.** Mod creators cannot sell access to a mod or its content (commissions allowed if not sold). The project is free; the MIT licence lets third parties sell copies of the code, which is in tension with this and with the Terms' non-commercial golden rule: ask TIS or add a licence note.
- **3.1 Ownership.** "You own mods that you create. We own Project Zomboid, our other property and everything in them." The project's own code is ours; game data stays theirs.
- **3.2 Licence to TIS.** Mod authors grant TIS a broad licence to their mods; irrelevant to us unless we publish mods.
- **4 and 7 (third-party content, modpacks).** Mods belong to their authors. The port runs a user's installed mods but ships none and never bundles or republishes them; testing against the Workshop folder is local only (`.local/golden/` is never committed).
- **8.1.1.** Names `info@theindiestone.com` as the address for questions to TIS: it is the same address the Terms give, so it is the right one to write to.
- **Valve rules (6.1.1).** The policy ties mods to Valve's Mod Content Usage Policy and the Steam Subscriber Agreement. Not read yet; relevant if the project ever touches the Workshop (it does not: it only reads installed mod folders).

To do: read Valve's two documents; decide the licence statement on commercial reuse in light of 2.4; the permission email asks about Lua mods (question 3 of the short email, or the follow-up).

## Licence of the Rust engine port (owner decision, 2026-11-06, corrected 2026-11-07; not legal advice)

**Decision.** The Rust port of the author's own engine (`crates/core/`, the engine-level plugins and the libraries derived from them: `pz-entities` and its
plugins, see docs/design/ecs.md section 18) is **not** licensed under Apache-2.0. It is **source-available** under the **Business Source License 1.1** (BUSL-1.1, a standard text, used
unmodified), with one **Additional Use Grant** that adds permission, a **Change Date** and a **Change License**. The owner chose BUSL over PolyForm texts (Strict: noncommercial only and no
changes or distribution; Internal Use: no distribution; neither says "only with this project", and neither converts) and over a handwritten licence (hardest to enforce and to trust).

**What the official text allows and requires (read 2026-11-07 from the BUSL 1.1 page of its steward, https://mariadb.com/bsl11/; stored in `tools/licence_texts/`).**

- The base grant: "The Licensor hereby grants you the right to copy, modify, create derivative works, redistribute, and make non-production use of the Licensed Work. The Licensor may make an
  Additional Use Grant, above, permitting limited production use." So copying, modifying, forking and redistributing are allowed to everyone by the base text (the licence travels with every
  copy); **production use is not** unless the grant gives it. "If your use of the Licensed Work does not comply with the requirements currently in effect as described in this License, you must
  purchase a commercial license from the Licensor, its affiliated entities, or authorized resellers, or you must refrain from using the Licensed Work."
- The grant may only add: the licensor covenants "To either: (a) specify an additional grant of rights to use that does not impose any additional restriction on the right granted in this
  License, as the Additional Use Grant; or (b) insert the text “None” to specify a Change Date. Not to modify this License in any other way." So **no restrictions, no changed text**: the
  earlier draft grant with prohibitions (no extracting, porting, independent distribution, forks, reimplementation) is **withdrawn**; it would have broken these covenants and the right to call
  the text BUSL.
- Change License: "To specify as the Change License the GPL Version 2.0 or any later version, or a license that is compatible with GPL Version 2.0 or a later version, where “compatible” means that
  software provided under the Change License can be included in a program with software provided under GPL Version 2.0 or a later version. Licensor may specify additional Change Licenses
  without limitation." So several Change Licenses are accepted, which fits `Apache-2.0 OR MIT`; both are commonly treated as compatible with the GPL (MIT with every version, Apache-2.0 with version 3); the text asks for a licence "compatible with GPL
  Version 2.0 or a later version".
- Change Date: "Effective on the Change Date, or the fourth anniversary of the first publicly available distribution of a specific version of the Licensed Work under this License, whichever comes
  first, the Licensor hereby grants you rights under the terms of the Change License, and the rights granted in the paragraph above terminate." and "This License applies separately for each version
  of the Licensed Work and the Change Date may vary for each version of the Licensed Work released by Licensor." So four years is the cap for each version, and a new version of the work gets its own
  parameters (the Licensed Work version and the Change Date); older versions keep theirs.

**What plain BUSL does and does not do.** It gives the owner what the project needs: anyone may read, build, test and modify the port, and may use it in production for this game, its mods and
plugins and its servers (the grant); anyone who wants to use it in production in another product needs the owner's commercial permission. It does **not** forbid copying the code for
non-production use, forking or redistribution with the licence attached, and it **cannot stop a reimplementation of the ideas**: copyright covers expression, not architecture. The owner's remedy for
the ideas is publishing the real engine, and the Change License makes that promise binding by the licence's own terms.

**Decided (owner, 2026-11-07).** The owner accepts that plain BUSL allows non-production forks, ports and experiments, and adds no restriction beyond the standard text: a fork or port that can only
be used without production use is of little practical use to anyone, and the owner's protection is that production use elsewhere needs his permission. **"Production use" is not defined in the
official text.** The README statement (`crates1/DIRECTORIES.md`) says in plain words, as a non-binding explanation and not a licence term, what the owner means: running or shipping the port, or
hosting a server of it, in any product or service other than this game. Whether an explanatory FAQ of that kind is enough is on the lawyer's list (docs/plans/licence-questions.md).

**Licence by directory (owner decision, 2026-11-07).** The licence is attached to directories, not to single files, and there is no per-file "not derived from the engine" marker. A directory
belongs to exactly one of three kinds, listed in `tools/licence_dirs.tsv` and explained in `crates1/DIRECTORIES.md`: **engine port** (BUSL-1.1 with the project grant: `crates1/core`, the
engine-level plugin directories that are ports of the C++ engine's plugins as they appear, `spikes/ecs-core`), **pzr game code** (every other directory: game plugins, renderer, rules, libraries
shared by path from the earlier implementation; not offered under any licence) and **third-party** (own LICENSE file, outside the Licensed Work). Rule: a directory belongs to exactly one kind; a file derived from
the C++ engine never lives outside an engine-port directory, and pzr game code never lives inside one. Each engine-port directory has a `LICENSE` file (the official BUSL text with the
parameters below) and every `.rs` file in it begins with the attribution header ("Rust port of eldritch engine (C++) by its author; source-available under BUSL-1.1 with the project grant
(docs/legal-notes.md)"); the header is attribution, not a separation marker. `python3 tools/check_licences.py` checks all of this (`--list` prints the table with each directory's status);
its tests are `tests/test_check_licences.py`.

**Parameters (in the `LICENSE` of `crates1/core` and `spikes/ecs-core`; the owner fills the open ones).**

| BUSL parameter | Value |
|---|---|
| Licensor | open: `[OWNER TO FILL: licensor name]` (the copyright holder; no handle and no personal URL in any repository file) |
| Licensed Work | the Rust port of the eldritch engine core in the directory of the LICENSE file (`crates1/core`: pz-entities; `spikes/ecs-core`: the throwaway spike); the version is open (`[OWNER TO FILL: version of the Licensed Work]`); directories with their own LICENSE file are not part of it |
| Additional Use Grant | written, exactly: "You may make production use of the Licensed Work to build, run, test, host servers for, or develop mods and plugins for the Project Zomboid port project contained in this repository." Nothing else may be added to it (the checker compares the sentence) |
| Change Date | open: `[OWNER TO FILL: at most four years after the first public release of each version]` |
| Change License | open: `[OWNER TO FILL: Apache-2.0 or MIT, or both as 'Apache-2.0 OR MIT']` |

**Open parameters (the table the owner works from; the same list with the order of work is docs/plans/licence-todo.md).**

| # | Placeholder | Where | Who |
|---|---|---|---|
| 1 | `[OWNER TO FILL: licensor name]` | `Licensor` in both LICENSE files | owner |
| 2 | `[OWNER TO FILL: version of the Licensed Work]` | `Licensed Work` in both LICENSE files | owner, at the first publication |
| 3 | `[OWNER TO FILL: at most four years after the first public release of each version]` | `Change Date` in both LICENSE files | owner |
| 4 | `[OWNER TO FILL: Apache-2.0 or MIT, or both as 'Apache-2.0 OR MIT']` | `Change License` in both LICENSE files | owner |

**Things to keep straight.**

- **The BUSL text is used unmodified** and copied from the official source, never retyped from memory. Done 2026-11-07 for both LICENSE files; the checker compares the terms with the stored official
  copy and the grant with the sentence above, so an edited text or an added restriction fails. Recheck against the page just before publication.
- **A lawyer is optional insurance, not a gate**, because no custom terms remain: the licence is a standard text with one added-permission sentence. What is still worth a read: the header of the LICENSE
  files (see below), the Change License wording, contributions, relicensing the ported code (sole copyright holder), the third-party exclusions and the README wording (docs/plans/licence-questions.md).
- **Third-party parts keep their own licences.** Anything in the port derived from lightyear or replicon (MIT or Apache-2.0), from the vendored libraries listed in the C++ engine's `NOTICE` and
  `LICENSE-THIRD`, or from other dependencies stays under its own licence with its notice; those directories carry their own LICENSE files and are excluded from the Licensed Work (`crates1/THIRD_PARTY_EXCLUSIONS.md`).
- **The owner must be the sole copyright holder** of the ported C++ code (its NOTICE says "eldritch engine contributors": confirm that nobody else contributed code, or get their permission) before
  relicensing it.
- **The page's header.** The official page now shows the terms but not the licence's parameter block or a copyright line; the LICENSE files carry a parameter block written from the licence's defined
  terms (Licensor, Licensed Work, Additional Use Grant, Change Date, Change License) and no copyright line. The owner may add the steward's copyright and trademark line from another copy of the text.
- **Where it applies.** The licence applies to the engine port directories only; the rest of the repository stays private and unlicensed, and the game-side rules about the original's material
  (docs/clean-room.md and the sections above) are unaffected. BUSL-licensed code is "source-available", not "open source" (the licence says so itself); the docs must not call it open source.
- The C++ engine's own licence (its repository currently carries Apache-2.0 files) is the owner's separate decision; this section is about the Rust port.

**README statement (owner, 2026-11-06 and 2026-11-07).** `crates1/DIRECTORIES.md` carries the short statement: what the port is (a port of the author's own engine, used to build this game; not the finished
or best engine), the licence by directory, the production-use grant, the Change Date and Change License once filled, and that the engine will be released later under Apache-2.0 OR MIT. It does not go into
the language of that release, and it does not claim that others may not port the ideas. To make the promise binding and not only a statement of intent, the Change License is Apache-2.0 or MIT (or both) and
the Change Date is the planned release or at most four years: the conversion then happens by the licence's own terms.
